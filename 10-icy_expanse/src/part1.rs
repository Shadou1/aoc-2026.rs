use crate::{Position, Tile, parse_input};

pub fn find_shortest_path_to_shelter_length(
    region: &[Vec<Tile>],
    from: Position,
    // to: Position,
) -> Option<usize> {
    let mut searched_positions: Vec<Vec<bool>> = region
        .iter()
        .map(|row| row.iter().map(|_tile| false).collect())
        .collect();
    let mut search_paths = vec![(from, 0)];

    while !search_paths.is_empty() {
        let mut new_search_paths = Vec::new();

        for (position, length) in search_paths {
            if searched_positions[position.y][position.x] {
                continue;
            }
            searched_positions[position.y][position.x] = true;

            for (y, x) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let Some(new_search_position) = position.y.checked_add_signed(y).and_then(|y| {
                    region
                        .get(y)
                        .and_then(|row| position.x.checked_add_signed(x).and_then(|x| row.get(x)))
                }) else {
                    continue;
                };

                // if position.y.strict_add_signed(y) == to.y
                //     && position.x.strict_add_signed(x) == to.x
                // {
                //     return Some(length + 1);
                // }

                match new_search_position {
                    Tile::Empty => new_search_paths.push((
                        Position {
                            x: position.x.strict_add_signed(x),
                            y: position.y.strict_add_signed(y),
                        },
                        length + 1,
                    )),
                    Tile::Crystal => continue,
                    Tile::Robot => continue,
                    Tile::Shelter => return Some(length + 1),
                }
            }
        }
        search_paths = new_search_paths;
    }

    None
}

pub fn solution(input: &str) -> u64 {
    let mut result = 1;
    let regions = parse_input(input);
    for region in regions {
        let mut shortest_path_lengths = 0;
        for robot_position in region.iter().enumerate().flat_map(|(row_i, row)| {
            row.iter()
                .enumerate()
                .filter(|(_col_i, tile)| matches!(tile, Tile::Robot))
                .map(move |(col_i, _tile)| Position { x: col_i, y: row_i })
        }) {
            shortest_path_lengths +=
                find_shortest_path_to_shelter_length(&region, robot_position).unwrap();
        }
        result *= shortest_path_lengths as u64;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
}
