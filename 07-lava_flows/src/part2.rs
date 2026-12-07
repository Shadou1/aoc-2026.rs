use std::{
    cmp::Ordering,
    collections::{BTreeMap, HashMap, HashSet},
};

use crate::{Location, Vec2};

pub fn resolve_location(
    search_location: (u32, usize),
    locations: &mut HashMap<u32, Vec<Location>>,
    searched_locations_indexes: &mut HashMap<u32, Vec<bool>>,
    // Vec<(Name, Location Index)>
    search_path: &mut Vec<(u32, usize)>,
) -> Vec2 {
    let (name, location_search_index) = search_location;

    println!();
    // for (name, locations) in locations.iter() {
    //     println!("{name:?} {locations:?}");
    // }
    println!("===========================");
    println!("Search path {search_path:?}");
    println!("Searching. Name: {name}, Index: {location_search_index}");

    if let Some(search_locations) = locations.get(&name) {
        if let Location::At(vec2) = search_locations[0] {
            println!("Already found {name} at {vec2:?}");
            return vec2;
        };

        for (search_index, &search_location) in search_locations
            .iter()
            .enumerate()
            .skip(location_search_index)
        {
            // let searched_indexes = searched_locations_indexes.get_mut(&name).unwrap();
            // if searched_indexes[search_index] {
            //     println!("Already searched index {search_index}");
            //     continue;
            // }

            // searched_indexes[search_index] = true;
            // if search_path.contains(&name) {
            //     continue;
            // }

            // let mut searched_so_far = vec![]

            match search_location {
                Location::From(from_name, offset) => {
                    if search_path.iter().any(|(name, _)| *name == from_name) {
                        // if search_path.contains(&(from_name, search_index)) {
                        println!("Already searching for {from_name}");
                        continue;
                    }
                    search_path.push((name, search_index));
                    // searched_indexes[search_index] = true;

                    println!("In From: About to search for {from_name}");
                    let from_vec2 = resolve_location(
                        (from_name, 0),
                        locations,
                        searched_locations_indexes,
                        search_path,
                    );
                    println!("Search finished for {from_name}, found {from_vec2:?}");
                    search_path.pop().unwrap();

                    let self_vec2 = Vec2 {
                        x: from_vec2.x + offset.x,
                        y: from_vec2.y + offset.y,
                    };

                    println!("From {from_name} : Found {name} at {self_vec2:?}");
                    locations.entry(name).and_modify(|locations| {
                        locations.clear();
                        locations.push(Location::At(self_vec2));
                    });
                    return self_vec2;
                }
                Location::Between(name1, name2) => {
                    if search_path.iter().any(|(name, _)| *name == name1) {
                        // if search_path.contains(&(name1, search_index)) {
                        println!("Already searching for {name1}");
                        continue;
                    }
                    if search_path.iter().any(|(name, _)| *name == name2) {
                        // if search_path.contains(&(name2, search_index)) {
                        println!("Already searching for {name2}");
                        continue;
                    }
                    search_path.push((name, search_index));
                    // searched_indexes[search_index] = true;

                    println!("In Between: About to search for {name1}");
                    let between1_vec2 = resolve_location(
                        (name1, 0),
                        locations,
                        searched_locations_indexes,
                        search_path,
                    );
                    println!("Search finished for {name1}, found {between1_vec2:?}");

                    println!("In Between: About to search for {name2}");
                    let between2_vec2 = resolve_location(
                        (name2, 0),
                        locations,
                        searched_locations_indexes,
                        search_path,
                    );
                    println!("Search finished for {name2}, found {between2_vec2:?}");

                    let self_vec2 = Vec2 {
                        x: ((between1_vec2.x + between2_vec2.x) / 2),
                        y: ((between1_vec2.y + between2_vec2.y) / 2),
                    };

                    println!("Between {name1} and {name2} : found {name} at {self_vec2:?}");
                    println!("Popping");
                    search_path.pop().unwrap();
                    locations.entry(name).and_modify(|locations| {
                        locations.clear();
                        locations.push(Location::At(self_vec2));
                    });
                    return self_vec2;
                }
                Location::BetweenRev(name1, name2) => {
                    if search_path.iter().any(|(name, _)| *name == name1) {
                        // if search_path.contains(&(name1, search_index)) {
                        println!("Already searching for {name1}");
                        continue;
                    }
                    if search_path.iter().any(|(name, _)| *name == name2) {
                        // if search_path.contains(&(name2, search_index)) {
                        println!("Already searching for {name2}");
                        continue;
                    }
                    search_path.push((name, search_index));
                    // searched_indexes[search_index] = true;

                    println!("In BetweenRev: About to search for {name1}");
                    let between1_vec2 = resolve_location(
                        (name1, 0),
                        locations,
                        searched_locations_indexes,
                        search_path,
                    );
                    println!("Search finished for {name1}, found {between1_vec2:?}");

                    println!("In BetweenRev: About to search for {name2}");
                    let between2_vec2 = resolve_location(
                        (name2, 0),
                        locations,
                        searched_locations_indexes,
                        search_path,
                    );
                    println!("Search finished for {name2}, found {between2_vec2:?}");

                    let self_vec2 = Vec2 {
                        x: between1_vec2.x * 2 - between2_vec2.x,
                        y: between1_vec2.y * 2 - between2_vec2.y,
                    };

                    println!("BetweenRev {name1} and {name2}: found {name} at {self_vec2:?}");
                    println!("Popping");
                    search_path.pop().unwrap();
                    locations.entry(name).and_modify(|locations| {
                        locations.clear();
                        locations.push(Location::At(self_vec2));
                    });
                    return self_vec2;
                }
                _ => panic!(),
            }
        }

        println!("Stepping back, popping");
        let last_search = search_path.pop().unwrap();
        // search_path.last_mut().unwrap().1 += 1;
        resolve_location(
            (last_search.0, last_search.1 + 1),
            locations,
            searched_locations_indexes,
            search_path,
        )
    } else {
        todo!()
    }
}

pub fn solution(input: &str) -> String {
    let mut locations: HashMap<u32, Vec<Location>> = input.lines().map(Location::from_line).fold(
        HashMap::new(),
        |mut locations, (name, location)| {
            locations
                .entry(name)
                .and_modify(|locations| locations.push(location))
                .or_insert(vec![location]);
            locations
        },
    );

    for (name, location_reversed) in input
        .lines()
        .filter_map(Location::from_line_reversed)
        .flatten()
    {
        locations
            .entry(name)
            .and_modify(|locations| locations.push(location_reversed))
            .or_insert(vec![location_reversed]);
    }

    // Simplify and sort locations
    for locations in locations.values_mut() {
        if let Some(&at_vec2) = locations
            .iter()
            .find(|location| matches!(location, Location::At(_)))
        {
            // Location::At(Vec2) exists in locations vector,
            // no need for other location types
            locations.clear();
            locations.push(at_vec2);
        } else {
            // From -> Between -> BetweenRev
            locations.sort_by(|a, b| match (a, b) {
                (Location::From(_, _), Location::Between(_, _)) => Ordering::Less,
                (Location::From(_, _), Location::BetweenRev(_, _)) => Ordering::Less,
                (Location::Between(_, _), Location::From(_, _)) => Ordering::Greater,
                (Location::Between(_, _), Location::BetweenRev(_, _)) => Ordering::Less,
                (Location::BetweenRev(_, _), Location::From(_, _)) => Ordering::Greater,
                (Location::BetweenRev(_, _), Location::Between(_, _)) => Ordering::Greater,
                _ => Ordering::Equal,
            });
        }
    }

    let mut searched_locations_indexes: HashMap<u32, Vec<bool>> = HashMap::from_iter(
        locations
            .iter()
            .map(|(key, locations)| (*key, vec![false; locations.len()])),
    );

    // for (name, locations) in locations.iter() {
    //     println!("{name:?} - {locations:?}");
    //     let mut unique_set = HashSet::new();
    //     for location in locations {
    //         if !unique_set.insert(location) {
    //             println!("!!!!!!!!!!Duplicate location: {location:?}");
    //         }
    //     }
    // }

    // let mut locations_reversed_counts: BTreeMap<u32, u8> = BTreeMap::new();
    // println!("Reversed");
    // locations_reversed.sort_by_key(|(name, _location)| *name);
    // for location in locations_reversed.iter() {
    //     locations_reversed_counts
    //         .entry(location.0)
    //         .and_modify(|count| *count += 1)
    //         .or_insert(1);
    //     println!("{location:?}");
    // }
    // for count in locations_reversed_counts.iter() {
    //     println!("{count:?}");
    // }

    // locations.entry(23).and_modify(|locations| {
    //     *locations = vec![Location::BetweenRev(7473274, 183)];
    // });

    let barrel = Location::fold_name("X");
    let location = resolve_location(
        (barrel, 0),
        &mut locations,
        &mut searched_locations_indexes,
        &mut Vec::new(),
    );

    // for (name, locations) in locations.iter() {
    //     println!("{name:?} - {locations:?}");
    // }

    format!("{},{}", location.x, location.y)
}

#[cfg(test)]
mod tests {
    use super::*;
}
