use std::{collections::HashMap, iter};

use crate::Light;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    x: usize,
    y: usize,
}

enum GridOperation {
    Rotate,
    Flip,
}

pub fn solution(input: &str) -> String {
    let mut lights: HashMap<u32, Light> = HashMap::new();

    for (id, connected_ids) in input.lines().map(|line| {
        let (id, connected_ids) = line.split_once('-').unwrap();
        (
            id.parse::<u32>().unwrap(),
            connected_ids
                .split(',')
                .map(|id| id.parse::<u32>().unwrap()),
        )
    }) {
        // TODO remove .clone
        let light = lights
            .entry(id)
            .and_modify(|light| light.add_connections(connected_ids.clone()))
            .or_insert(Light::new(id, connected_ids.clone()));
        for connected_id in connected_ids {
            let connected_light = lights
                .entry(connected_id)
                .and_modify(|light| light.add_connections(iter::once(id)))
                .or_insert(Light::new(connected_id, iter::once(id)));
        }
    }

    let mut side_lights: Vec<&Light> = Vec::new();

    // any corner
    let corner1 = lights
        .values()
        .find(|light| light.get_connections_count() == 2)
        .unwrap();
    side_lights.push(corner1);

    // follow side lights
    let mut last_light_id = 0;
    let mut working_light = corner1;
    loop {
        let light_with_3_connections = working_light.iter_connections().find_map(|id| {
            let connected_light = lights.get(&id).unwrap();
            if connected_light.id != last_light_id && connected_light.get_connections_count() == 3 {
                Some(connected_light)
            } else {
                None
            }
        });
        if let Some(light_with_3_connections) = light_with_3_connections {
            last_light_id = working_light.id;
            working_light = light_with_3_connections;
            side_lights.push(light_with_3_connections);
        } else {
            break;
        }
    }

    // opposing corner
    let corner2 = working_light
        .iter_connections()
        .find_map(|id| {
            let connected_light = lights.get(&id).unwrap();
            if connected_light.id != last_light_id && connected_light.get_connections_count() == 2 {
                Some(connected_light)
            } else {
                None
            }
        })
        .unwrap();
    side_lights.push(corner2);

    let side_len = side_lights.len();
    // println!("Side len: {side_len}");
    let mut grid = vec![vec![0; side_len]; side_len];

    let mut coordinates: HashMap<u32, Position> = HashMap::new();
    coordinates.insert(corner1.id, Position { x: 0, y: 0 });
    grid[0][0] = corner1.id;
    // two connected lights
    coordinates.insert(corner1.connections[0].unwrap(), Position { x: 1, y: 0 });
    grid[0][1] = corner1.connections[0].unwrap();
    coordinates.insert(corner1.connections[1].unwrap(), Position { x: 0, y: 1 });
    grid[1][0] = corner1.connections[1].unwrap();

    let mut working_lights: Vec<&Light> = corner1
        .iter_connections()
        .map(|id| lights.get(&id).unwrap())
        .collect();

    while !working_lights.is_empty() {
        let mut new_working_lights = Vec::new();
        for light in working_lights {
            let light_position = *coordinates.get(&light.id).unwrap();
            // println!("Working: {}, {light_position:?}", light.id);

            for connected_id in light.iter_connections() {
                if coordinates.contains_key(&connected_id) {
                    continue;
                }

                // println!("Connected: {connected_id}");

                let connected_light = lights.get(&connected_id).unwrap();
                new_working_lights.push(connected_light);

                match connected_light.get_connections_count() {
                    2 | 3 => {
                        let self_pos = match light_position {
                            // TODO ugly
                            Position { x: 0, y } if y < side_len - 1 => Position { x: 0, y: y + 1 },
                            Position { x, y: 0 } if x < side_len - 1 => Position { x: x + 1, y: 0 },
                            Position { x, y } if x == side_len - 1 => Position { x, y: y + 1 },
                            Position { x, y } if y == side_len - 1 => Position { x: x + 1, y },
                            _ => panic!(),
                        };
                        grid[self_pos.y][self_pos.x] = connected_id;
                        // corner or side
                        coordinates.insert(connected_id, self_pos);
                    }
                    4 => {
                        // inside grid
                        let mut connected_positions = connected_light
                            .iter_connections()
                            .filter_map(|id| coordinates.get(&id));
                        let connected_pos1 = connected_positions.next().unwrap();
                        let connected_pos2 = connected_positions.next().unwrap();
                        assert_eq!(connected_positions.count(), 0);
                        // because of bfs and sorted working_lights,
                        // self_pos will always be this
                        let self_pos = Position {
                            x: connected_pos1.x.max(connected_pos2.x),
                            y: connected_pos1.y.max(connected_pos2.y),
                        };
                        grid[self_pos.y][self_pos.x] = connected_id;
                        coordinates.insert(connected_id, self_pos);
                    }
                    _ => panic!(),
                }
            }
        }
        working_lights = new_working_lights;
        // TODO costly
        // make sure to consider lights in order: corner -> side -> inside
        working_lights.sort_by_key(|light| light.get_connections_count());
    }

    println!("Unoriented grid");
    for row in grid.iter() {
        for id in row {
            print!("{id:>4} ");
        }
        println!()
    }
    println!();

    let operations = [
        GridOperation::Rotate,
        GridOperation::Flip,
        GridOperation::Rotate,
        GridOperation::Flip,
        GridOperation::Rotate,
        GridOperation::Flip,
        GridOperation::Rotate,
        GridOperation::Flip,
    ];

    'orientation: for operation in operations {
        let mut new_grid = vec![vec![0; side_len]; side_len];
        match operation {
            GridOperation::Rotate => {
                for y in 0..side_len {
                    for x in 0..side_len {
                        new_grid[x][side_len - 1 - y] = grid[y][x]
                    }
                }
            }
            GridOperation::Flip => {
                for y in 0..side_len {
                    for x in 0..side_len {
                        new_grid[side_len - 1 - x][y] = grid[x][y]
                    }
                }
            }
        }
        grid = new_grid;

        for row in grid.iter() {
            for id in row {
                print!("{id:>4} ");
            }
            println!()
        }

        let mut modified_cooridates: HashMap<u32, Position> = HashMap::new();
        // let new_id1_pos = Position { x: 11, y: 20 };
        // let new_id2_pos = Position { x: 10, y: 22 };
        // let new_id3_pos = Position { x: 12, y: 20 };
        let new_id1_pos = Position { x: 47, y: 30 };
        let new_id2_pos = Position { x: 29, y: 59 };
        let new_id3_pos = Position { x: 56, y: 35 };

        modified_cooridates.insert(1, new_id1_pos);
        modified_cooridates.insert(2, new_id2_pos);
        modified_cooridates.insert(3, new_id3_pos);

        let id1_index = grid
            .iter()
            .enumerate()
            .find_map(|(y, row)| row.iter().position(|id| *id == 1).map(|x| (y, x)))
            .unwrap();

        let mut new_pos = new_id1_pos;
        // check lower rectangle (id1 row included)
        for y in id1_index.0..side_len {
            // check right side (id1 col included)
            new_pos.x = new_id1_pos.x - 1;
            for x in id1_index.1..side_len {
                new_pos.x += 1;
                let actual_pos = modified_cooridates.entry(grid[y][x]).or_insert(new_pos);
                if *actual_pos != new_pos {
                    println!(
                        "Id: {}, New: {new_pos:?}, Actual: {actual_pos:?}",
                        grid[y][x]
                    );
                    continue 'orientation;
                }
            }
            // check left side
            new_pos.x = new_id1_pos.x;
            for x in (0..id1_index.1).rev() {
                new_pos.x -= 1;
                let actual_pos = modified_cooridates.entry(grid[y][x]).or_insert(new_pos);
                if *actual_pos != new_pos {
                    println!(
                        "Id: {}, New: {new_pos:?}, Actual: {actual_pos:?}",
                        grid[y][x]
                    );
                    continue 'orientation;
                }
            }
            new_pos.y += 1;
        }
        // check upper rectangle
        for y in (0..id1_index.0).rev() {
            // check right side (id1 col included)
            new_pos.x = new_id1_pos.x - 1;
            for x in id1_index.1..side_len {
                new_pos.x += 1;
                let actual_pos = modified_cooridates.entry(grid[y][x]).or_insert(new_pos);
                if *actual_pos != new_pos {
                    println!(
                        "Id: {}, New: {new_pos:?}, Actual: {actual_pos:?}",
                        grid[y][x]
                    );
                    continue 'orientation;
                }
            }
            // check left side
            new_pos.x = new_id1_pos.x;
            for x in (0..id1_index.1).rev() {
                new_pos.x -= 1;
                let actual_pos = modified_cooridates.entry(grid[y][x]).or_insert(new_pos);
                if *actual_pos != new_pos {
                    println!(
                        "Id: {}, New: {new_pos:?}, Actual: {actual_pos:?}",
                        grid[y][x]
                    );
                    continue 'orientation;
                }
            }
            new_pos.y -= 1;
        }

        // correct orientation, return result
        // let id2026_pos = modified_cooridates.get(&7).unwrap();
        let id2026_pos = modified_cooridates.get(&2026).unwrap();
        return format!("{},{}", id2026_pos.x, id2026_pos.y);
    }

    panic!("Couldn't find correct grid orientation");
}

#[cfg(test)]
mod tests {
    use super::*;
}
