use std::collections::HashMap;

use crate::{Location, Vec2};

pub fn resolve_location(name: u32, locations: &mut HashMap<u32, Location>) -> Vec2 {
    let location = *locations.get(&name).unwrap();
    match location {
        Location::At(vec2) => vec2,
        Location::From(from_name, offset) => {
            let from_vec2 = resolve_location(from_name, locations);
            let self_vec2 = Vec2 {
                x: from_vec2.x + offset.x,
                y: from_vec2.y + offset.y,
            };

            locations.insert(name, Location::At(self_vec2));
            self_vec2
        }
        Location::Between(name1, name2) => {
            let between1_vec2 = resolve_location(name1, locations);
            let between2_vec2 = resolve_location(name2, locations);
            let self_vec2 = Vec2 {
                x: ((between1_vec2.x + between2_vec2.x) / 2),
                y: ((between1_vec2.y + between2_vec2.y) / 2),
            };

            locations.insert(name, Location::At(self_vec2));
            self_vec2
        }
        _ => panic!(),
    }
}

pub fn solution(input: &str) -> String {
    let mut locations: HashMap<_, _> = input.lines().map(Location::from_line).collect();
    let shovel = Location::fold_name("SHOVEL");
    let location = resolve_location(shovel, &mut locations);
    // for location in locations {
    //     println!("{location:?}");
    // }

    format!("{},{}", location.x, location.y)
}

#[cfg(test)]
mod tests {
    use super::*;
}
