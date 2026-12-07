pub mod part1;
pub mod part2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vec2 {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Location {
    At(Vec2),
    From(u32, Vec2),
    Between(u32, u32),
    BetweenRev(u32, u32),
}

impl Location {
    pub fn fold_name(name: &str) -> u32 {
        name.bytes().enumerate().fold(0, |folded_name, (i, byte)| {
            folded_name + ((b'Z' - b'A' + 1) as u32).pow(i as u32) * (byte - b'A') as u32
        })
    }

    pub fn from_line(line: &str) -> (u32, Location) {
        let (name, description) = line.split_once(' ').unwrap();
        let folded_name = Location::fold_name(name);

        let location = match &description[0..=4] {
            "is at" => {
                let (x, y) = description[6..].split_once(',').unwrap();
                Location::At(Vec2 {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                })
            }
            "is be" => {
                let (name1, name2) = description[11..].split_once(" and ").unwrap();
                Location::Between(Location::fold_name(name1), Location::fold_name(name2))
            }
            _ => {
                // is Vec2 from NAME
                let (vec2, name) = description[3..].split_once(" from ").unwrap();
                let (x, y) = vec2.split_once(',').unwrap();
                Location::From(
                    Location::fold_name(name),
                    Vec2 {
                        x: x.parse().unwrap(),
                        y: y.parse().unwrap(),
                    },
                )
            }
        };

        (folded_name, location)
    }

    pub fn from_line_reversed(line: &str) -> Option<Vec<(u32, Location)>> {
        let (name, description) = line.split_once(' ').unwrap();
        let folded_name = Location::fold_name(name);

        match &description[0..=4] {
            "is at" => None,
            "is be" => {
                let (name1, name2) = description[11..].split_once(" and ").unwrap();
                let name1_folded = Location::fold_name(name1);
                let name2_folded = Location::fold_name(name2);
                Some(vec![
                    (
                        name1_folded,
                        Location::BetweenRev(folded_name, name2_folded),
                    ),
                    (
                        name2_folded,
                        Location::BetweenRev(folded_name, name1_folded),
                    ),
                ])
            }
            _ => {
                // is Vec2 from NAME
                let (vec2, name) = description[3..].split_once(" from ").unwrap();
                let (x, y) = vec2.split_once(',').unwrap();
                Some(vec![(
                    Location::fold_name(name),
                    Location::From(
                        folded_name,
                        Vec2 {
                            x: -(x.parse::<i32>().unwrap()),
                            y: -(y.parse::<i32>().unwrap()),
                        },
                    ),
                )])
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
