use std::{
    collections::{HashMap, HashSet},
    iter,
};

#[derive(Debug)]
pub struct Light {
    id: u32,
    connections: [Option<u32>; 4],
}

impl Light {
    pub fn new(id: u32, mut connected_ids: impl Iterator<Item = u32>) -> Self {
        Self {
            id,
            connections: core::array::from_fn(|_i| connected_ids.next()),
        }
    }

    pub fn from_line(s: &str) -> Self {
        let (id, connection_ids) = s.split_once('-').unwrap();
        let mut connection_ids = connection_ids.split(',').map(|id| id.parse().unwrap());
        Self {
            id: id.parse().unwrap(),
            connections: core::array::from_fn(|_i| connection_ids.next()),
        }
    }

    pub fn add_connections(&mut self, mut ids: impl Iterator<Item = u32>) {
        for self_connection_id in self.connections.iter_mut() {
            if self_connection_id.is_none() {
                *self_connection_id = ids.next();
            }
        }
    }

    pub fn get_connections_count(&self) -> usize {
        self.connections
            .iter()
            .position(|id| id.is_none())
            .unwrap_or(4)
    }
}

pub fn solution(input: &str) -> u32 {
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
    // println!("Corner: {corner1:?}");
    side_lights.push(corner1);

    // follow side lights
    let mut last_light_id = 0;
    let mut working_light = corner1;
    loop {
        let light_with_3_connections = working_light.connections.iter().find_map(|id| {
            let Some(id) = id else {
                return None;
            };
            let connected_light = lights.get(id).unwrap();
            if connected_light.id != last_light_id && connected_light.get_connections_count() == 3 {
                Some(connected_light)
            } else {
                None
            }
        });
        if let Some(light_with_3_connections) = light_with_3_connections {
            // println!("Side: {light_with_3_connections:?}");
            last_light_id = working_light.id;
            working_light = light_with_3_connections;
            side_lights.push(light_with_3_connections);
        } else {
            break;
        }
    }

    // opposing corner
    let corner2 = working_light
        .connections
        .iter()
        .find_map(|id| {
            let Some(id) = id else {
                return None;
            };
            let connected_light = lights.get(id).unwrap();
            if connected_light.id != last_light_id && connected_light.get_connections_count() == 2 {
                Some(connected_light)
            } else {
                None
            }
        })
        .unwrap();
    // println!("Corner: {corner2:?}");
    side_lights.push(corner2);

    let side_len = side_lights.len();
    let side_middle = side_lights[side_len / 2];
    // println!("Side length: {}", side_len);

    // follow lights with 4 connections
    // avoid lights that do not lead to middle light
    // TODO no need to store all visited lights, only last 3/2 is needed
    let mut visited_lights: HashSet<u32> = HashSet::new();
    visited_lights.insert(side_lights[side_len / 2 - 1].id);
    visited_lights.insert(side_lights[side_len / 2 + 1].id);
    let mut last_light_id = 0;
    let mut working_light = side_middle;

    for _i in 0..side_len / 2 {
        // update visited
        for connected_id in working_light.connections.iter().filter_map(|id| *id) {
            let connected_light = lights.get(&connected_id).unwrap();
            for connected_id in connected_light.connections.iter().filter_map(|id| *id) {
                if visited_lights.contains(&connected_id) {
                    visited_lights.insert(connected_light.id);
                }
            }
        }

        let light_with_4_connections = working_light.connections.iter().find_map(|id| {
            let Some(id) = id else {
                return None;
            };
            let connected_light = lights.get(id).unwrap();
            for connected_id in connected_light.connections.iter().filter_map(|id| *id) {
                if visited_lights.contains(&connected_id) {
                    // not the middle light
                    return None;
                }
            }
            if connected_light.id != last_light_id && connected_light.get_connections_count() == 4 {
                Some(connected_light)
            } else {
                None
            }
        });
        let Some(light_with_4_connections) = light_with_4_connections else {
            panic!("No middle light found");
        };
        // println!("middle: {light_with_4_connections:?}");
        last_light_id = working_light.id;
        working_light = light_with_4_connections;
    }

    // working_light is now the middle light
    working_light.id
}

#[cfg(test)]
mod tests {
    use super::*;
}
