pub mod part1;
pub mod part2;

#[derive(Debug, Clone, Copy)]
pub struct Position {
    x: usize,
    y: usize,
}

#[derive(Debug, Clone, Copy)]
pub enum Tile {
    Empty,
    Crystal,
    Robot,
    Shelter,
}

impl Tile {
    pub fn from_byte(byte: u8) -> Self {
        match byte {
            b'.' => Self::Empty,
            b'#' => Self::Crystal,
            b'@' => Self::Robot,
            b'S' => Self::Shelter,
            _ => panic!(),
        }
    }
}

type Region = Vec<Vec<Tile>>;

pub fn parse_input(input: &str) -> Vec<Region> {
    input
        .trim()
        .split("\n\n")
        .map(|region| {
            region
                .lines()
                .map(|line| line.bytes().map(Tile::from_byte).collect())
                .collect()
        })
        .collect()
}

pub fn parse_input_individual_regions(input: &str) -> Vec<Vec<Region>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
}
