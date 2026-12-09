use std::{
    collections::{BTreeMap, HashMap},
    hash::Hash,
    mem,
    ops::{Add, Div, Mul, Neg, Sub},
};

pub mod part1;
pub mod part2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Vec2 {
    x: i32,
    y: i32,
}

impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Neg for Vec2 {
    type Output = Vec2;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl Div<i32> for Vec2 {
    type Output = Vec2;

    fn div(self, rhs: i32) -> Self::Output {
        if self.x % rhs != 0 || self.y % rhs != 0 {
            panic!("Not exact division");
        }

        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl Mul<i32> for Vec2 {
    type Output = Vec2;

    fn mul(self, rhs: i32) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Location {
    At(Vec2),                      // X1 = Vec2
    From(u32, Vec2),               // X1 = X2 + Vec2
    Between(u32, u32),             // X1 = (X2 + X3) / 2
    BetweenOneKnown(u32, Vec2),    // X1 = (Vec2 + X2) / 2
    BetweenOneKnownRev(u32, Vec2), // X1 = 2 * X2 - Vec2
    // BetweenReducedToFrom(u32, Vec2),
    BetweenRev(u32, u32),          // X1 = 2 * X2 - X3
    BetweenRevOneKnown(u32, Vec2), // X1 = 2 * Vec2 - X2
}

// impl PartialEq for Location {
//     fn eq(&self, other: &Self) -> bool {
//         match (self, other) {
//             (Self::At(l0), Self::At(r0)) => l0 == r0,
//             (Self::From(l0, l1), Self::From(r0, r1)) => l0 == r0 && l1 == r1,
//             (Self::Between(l0, l1), Self::Between(r0, r1)) => {
//                 (l0 == r0 && l1 == r1) || (l0 == r1) && (l1 == r0)
//             }
//             (Self::BetweenRev(l0, l1), Self::BetweenRev(r0, r1)) => l0 == r0 && l1 == r1,
//             _ => false,
//         }
//     }
// }

// impl Eq for Location {}

// impl Hash for Location {
//     fn hash<H: Hasher>(&self, state: &mut H) {
//         core::mem::discriminant(self).hash(state);
//         match self {
//             Location::At(vec2) => vec2.hash(state),
//             Location::From(name, vec2) => {
//                 name.hash(state);
//                 vec2.hash(state);
//             }
//             Location::Between(name1, name2) => {
//                 if name1 < name2 {
//                     name1.hash(state);
//                     name2.hash(state);
//                 } else {
//                     name2.hash(state);
//                     name1.hash(state);
//                 }
//             }
//             Location::BetweenRev(name1, name2) => {
//                 name1.hash(state);
//                 name2.hash(state);
//             }
//         }
//     }
// }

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
                let mut folded_name1 = Location::fold_name(name1);
                let mut folded_name2 = Location::fold_name(name2);
                if folded_name2 < folded_name1 {
                    mem::swap(&mut folded_name1, &mut folded_name2);
                }
                Location::Between(folded_name1, folded_name2)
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

    pub fn reverse(&self, name: u32) -> Option<Vec<(u32, Self)>> {
        // if name == 183 {
        //     println!("Trying 183");
        //     println!("{self:?}");
        // }
        match self {
            Location::At(_) => None,
            Location::From(from_name, offset) => Some(vec![(
                *from_name,
                Self::From(
                    name,
                    Vec2 {
                        x: -offset.x,
                        y: -offset.y,
                    },
                ),
            )]),
            Location::Between(between1, between2) => Some(vec![
                (*between1, Location::BetweenRev(name, *between2)),
                (*between2, Location::BetweenRev(name, *between1)),
            ]),
            Location::BetweenOneKnown(_, _) => None,
            Location::BetweenOneKnownRev(_, _) => None,
            Location::BetweenRev(_, _) => None,
            Location::BetweenRevOneKnown(_, _) => None,
        }
    }

    pub fn reduce(
        &self,
        name: u32,
        locations: &mut BTreeMap<u32, Vec<Location>>,
    ) -> Option<Vec<(u32, Self)>> {
        match self {
            Location::At(_) => None,

            &Location::From(from_name, offset) => {
                if let Location::At(vec2) = locations.get(&from_name).unwrap()[0] {
                    Some(vec![(name, Location::At(vec2 + offset))])
                } else {
                    None
                }
            }

            &Location::Between(between_name1, between_name2) => {
                let locations_name1 = locations.get(&between_name1).unwrap();
                let locations_name2 = locations.get(&between_name2).unwrap();

                if let Location::At(between1_vec2) = locations_name1[0]
                    && let Location::At(between2_vec2) = locations_name2[0]
                {
                    // Both locations known
                    return Some(vec![(
                        name,
                        Location::At((between1_vec2 + between2_vec2) / 2),
                    )]);
                } else if let Location::At(between1_vec2) = locations_name1[0] {
                    // First location known
                    return Some(vec![
                        (
                            name,
                            Location::BetweenOneKnown(between_name2, between1_vec2),
                        ),
                        (
                            between_name2,
                            Location::BetweenOneKnownRev(name, between1_vec2),
                        ),
                    ]);
                } else if let Location::At(between2_vec2) = locations_name2[0] {
                    // Second location known
                    return Some(vec![
                        (
                            name,
                            Location::BetweenOneKnown(between_name1, between2_vec2),
                        ),
                        (
                            between_name1,
                            Location::BetweenOneKnownRev(name, between2_vec2),
                        ),
                    ]);
                }
                // TODO other reduces may be possible
                None
            }

            &Location::BetweenRev(center_name, end_name) => {
                let locations_center = locations.get(&center_name).unwrap();
                let locations_end = locations.get(&end_name).unwrap();

                if let Location::At(center_vec2) = locations_center[0]
                    && let Location::At(end_vec2) = locations_end[0]
                {
                    // Both locations known
                    return Some(vec![(name, Location::At(center_vec2 * 2 - end_vec2))]);
                } else if let Location::At(center_vec2) = locations_center[0] {
                    // Center location known
                    return Some(vec![
                        (name, Location::BetweenRevOneKnown(end_name, center_vec2)),
                        (end_name, Location::BetweenRevOneKnown(name, center_vec2)),
                    ]);
                } else if let Location::At(end_vec2) = locations_end[0] {
                    // Second location known
                    return Some(vec![
                        (name, Location::BetweenOneKnownRev(center_name, end_vec2)),
                        // With minus
                        (center_name, Location::BetweenOneKnown(name, end_vec2)),
                    ]);
                }

                // TODO other reduces may be possible
                None
            }

            &Location::BetweenOneKnown(unknown_name, known_vec2) => {
                let locations_unknown = locations.get(&unknown_name).unwrap();
                if let Location::At(unknown_vec2) = locations_unknown[0] {
                    return Some(vec![(name, Location::At((known_vec2 + unknown_vec2) / 2))]);
                }

                // TODO other reduces may be possible
                None
            }

            &Location::BetweenOneKnownRev(unknown_name, known_vec2) => {
                let locations_unknown = locations.get(&unknown_name).unwrap();
                if let Location::At(unknown_vec2) = locations_unknown[0] {
                    return Some(vec![(name, Location::At(unknown_vec2 * 2 - known_vec2))]);
                }

                // TODO other reduces may be possible
                None
            }

            &Location::BetweenRevOneKnown(unknown_name, known_vec2) => {
                let locations_unknown = locations.get(&unknown_name).unwrap();
                if let Location::At(unknown_vec2) = locations_unknown[0] {
                    return Some(vec![(name, Location::At(known_vec2 * 2 - unknown_vec2))]);
                }

                // TODO other reduces may be possible
                None
            }
        }
    }

    // pub fn try_between_to_from(between: Location, from: Location) -> Option<Location> {
    //     if let Location::Between(name_between1, name_between2) = between
    //         && let Location::From(name_from, offset) = from
    //     {
    //         if name_between1 == name_from {
    //             return Some(Location::From(
    //                 name_between2,
    //                 Vec2 {
    //                     x: -(offset.x * 2),
    //                     y: -(offset.y * 2),
    //                 },
    //             ));
    //         } else if name_between2 == name_from {
    //             return Some(Location::From(
    //                 name_between1,
    //                 Vec2 {
    //                     x: -(offset.x * 2),
    //                     y: -(offset.y * 2),
    //                 },
    //             ));
    //         }
    //     }
    //
    //     None
    // }

    // pub fn try_betweenrev_to_from(between: Location, from: Location) -> Option<Location> {
    //     if let Location::BetweenRev(name_between1, name_between2) = between
    //         && let Location::From(name_from, offset) = from
    //     {
    //         if name_between1 == name_from {
    //             return Some(Location::From(
    //                 name_between2,
    //                 Vec2 {
    //                     x: -(offset.x * 2),
    //                     y: -(offset.y * 2),
    //                 },
    //             ));
    //         } else if name_between2 == name_from {
    //             return Some(Location::From(
    //                 name_between1,
    //                 Vec2 {
    //                     x: -(offset.x * 2),
    //                     y: -(offset.y * 2),
    //                 },
    //             ));
    //         }
    //     }
    //
    //     None
    // }
}

#[cfg(test)]
mod tests {
    use super::*;
}
