pub mod part1;
pub mod part2;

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

    pub fn iter_connections(&self) -> impl Iterator<Item=u32> {
        self.connections.iter().filter_map(|id| *id)
    }

    pub fn get_connections_count(&self) -> usize {
        self.connections
            .iter()
            .position(|id| id.is_none())
            .unwrap_or(4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
