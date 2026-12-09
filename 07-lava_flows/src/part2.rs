use std::{
    cmp::Ordering,
    collections::{BTreeMap, HashMap},
};

use crate::{Location, Vec2};

pub fn resolve_location(
    search_location: (u32, usize),
    locations: &mut HashMap<u32, Vec<Location>>,
    searched_locations_indexes: &mut HashMap<u32, Vec<bool>>,
    // Vec<(Name, Location Index)>
    search_path: &mut Vec<(u32, usize)>,
) -> Option<Vec2> {
    let (name, location_search_index) = search_location;

    println!();
    // for (name, locations) in locations.iter() {
    //     println!("{name:?} {locations:?}");
    // }
    println!("===========================");
    println!("Search path {search_path:?}");
    println!("Searching. Name: {name}, Index: {location_search_index}");

    let Some(search_location) = locations.get(&name) else {
        todo!();
    };
    let search_locations = search_location.clone();

    if let Location::At(vec2) = search_locations[0] {
        println!("Already found {name} at {vec2:?}");
        return Some(vec2);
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
                let Some(from_vec2) = resolve_location(
                    (from_name, 0),
                    locations,
                    searched_locations_indexes,
                    search_path,
                ) else {
                    println!("In From: Couldn't find {from_name}");
                    continue;
                };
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

                return Some(self_vec2);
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
                let Some(between1_vec2) = resolve_location(
                    (name1, 0),
                    locations,
                    searched_locations_indexes,
                    search_path,
                ) else {
                    println!("In Between: Couldn't find {name1}");
                    continue;
                };
                println!("Search finished for {name1}, found {between1_vec2:?}");

                println!("In Between: About to search for {name2}");
                let Some(between2_vec2) = resolve_location(
                    (name2, 0),
                    locations,
                    searched_locations_indexes,
                    search_path,
                ) else {
                    println!("In Between: Couldn't find {name2}");
                    continue;
                };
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

                return Some(self_vec2);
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
                let Some(between1_vec2) = resolve_location(
                    (name1, 0),
                    locations,
                    searched_locations_indexes,
                    search_path,
                ) else {
                    println!("In BetweenRev: Couldn't find {name1}");
                    continue;
                };
                println!("Search finished for {name1}, found {between1_vec2:?}");

                println!("In BetweenRev: About to search for {name2}");
                let Some(between2_vec2) = resolve_location(
                    (name2, 0),
                    locations,
                    searched_locations_indexes,
                    search_path,
                ) else {
                    println!("In BetweenRev: Couldn't find {name1}");
                    continue;
                };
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

                return Some(self_vec2);
            }
            _ => panic!(),
        }
    }

    println!("Stepping back, popping");
    let last_search = search_path.pop();
    return None;
    // search_path.last_mut().unwrap().1 += 1;
    // resolve_location(
    //     (last_search.0, last_search.1 + 1),
    //     locations,
    //     searched_locations_indexes,
    //     search_path,
    // )
}

pub fn solution(input: &str) -> String {
    let mut locations: BTreeMap<u32, Vec<Location>> = input.lines().map(Location::from_line).fold(
        BTreeMap::new(),
        |mut locations, (name, location)| {
            locations
                .entry(name)
                .and_modify(|locations| locations.push(location))
                .or_insert(vec![location]);
            locations
        },
    );

    // Add reversed locations
    let mut reversed_locations = Vec::new();
    for (&name, search_locations) in locations.iter() {
        for location in search_locations {
            if let Some(locations_reversed) = location.reverse(name) {
                reversed_locations.extend(locations_reversed.into_iter());
            }
        }
    }
    for (name, to_add_location) in reversed_locations {
        locations
            .entry(name)
            .and_modify(|locations| {
                locations.push(to_add_location);
            })
            .or_insert(vec![to_add_location]);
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
                (Location::From(name_l, vec2_l), Location::From(name_r, vec2_r)) => {
                    match name_l.cmp(name_r) {
                        Ordering::Equal => vec2_l.cmp(vec2_r),
                        ordering => ordering,
                    }
                }
                (Location::Between(name1_l, name2_l), Location::Between(name1_r, name2_r)) => {
                    match name1_l.cmp(name1_r) {
                        Ordering::Equal => name2_l.cmp(name2_r),
                        ordering => ordering,
                    }
                }
                (
                    Location::BetweenRev(name1_l, name2_l),
                    Location::BetweenRev(name1_r, name2_r),
                ) => match name1_l.cmp(name1_r) {
                    Ordering::Equal => name2_l.cmp(name2_r),
                    ordering => ordering,
                },
                _ => Ordering::Equal,
            });
        }
    }

    // Add additional From locations
    // println!("Searching new From locations");
    // for (name, locations) in locations.iter_mut() {
    //     for i in 0..locations.len() {
    //         for j in i + 1..locations.len() {
    //             if let Some(new_from_location) =
    //                 Location::try_between_to_from(locations[j], locations[i])
    //             {
    //                 println!("Found new between to from location {new_from_location:?}");
    //                 println!("{name:?} {locations:?}");
    //                 locations.push(new_from_location);
    //             }
    //         }
    //     }
    // }

    // let mut searched_locations_indexes: HashMap<u32, Vec<bool>> = HashMap::from_iter(
    //     locations
    //         .iter()
    //         .map(|(key, locations)| (*key, vec![false; locations.len()])),
    // );

    // for (name, locations) in locations.iter() {
    //     println!("{name:?} - {locations:?}");
    //     let mut unique_set = HashSet::new();
    //     for location in locations {
    //         if !unique_set.insert(location) {
    //             println!("!!!!!!!!!!Duplicate location: {location:?}");
    //             panic!()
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

    // println!("FIRST PASS");
    // let location = resolve_location(
    //     (barrel, 0),
    //     &mut locations,
    //     &mut searched_locations_indexes,
    //     &mut Vec::new(),
    // );
    // println!("{location:?}");

    // println!("SECOND PASS");
    // let location = resolve_location(
    //     (barrel, 0),
    //     &mut locations,
    //     &mut searched_locations_indexes,
    //     &mut Vec::new(),
    // );
    // println!("{location:?}");

    // Continuously search through locations at depth 1
    let mut full_passes = 0;
    let mut found_something;
    // TODO borrow checker
    let names: Vec<u32> = locations.keys().copied().collect();
    while !matches!(locations.get(&barrel).unwrap()[0], Location::At(_)) {
        full_passes += 1;
        found_something = false;
        println!("========\nPass {full_passes:>3}\n========");
        for (name, locations) in locations.iter() {
            println!("{name:?} - {locations:?}");
        }
        println!();
        println!("===========\nActions {full_passes:>3}\n===========");

        // Search for new locations
        for &name in names.iter() {
            let search_locations = locations.get(&name).unwrap().clone();
            if let Location::At(_) = search_locations[0] {
                continue;
            }

            let mut concrete_location = None;
            let mut unchanged_search_locations = Vec::new();
            let mut new_search_locations_by_name = Vec::new();

            println!("Searching {name} locations");
            for search_location in search_locations {
                let reduced_locations = search_location.reduce(name, &mut locations);

                let Some(reduced_locations) = reduced_locations else {
                    // Couldn't reduce, keep the old location
                    unchanged_search_locations.push(search_location);
                    continue;
                };

                if matches!(reduced_locations[0], (_, Location::At(_))) {
                    // Reduced to concrete location
                    println!("\tFound concrete for {name} - {:?}", reduced_locations[0]);
                    found_something = true;
                    // new_search_locations_by_name.clear();
                    // new_search_locations_by_name.push(reduced_locations[0]);
                    concrete_location = Some(reduced_locations[0].1);
                    // break;
                    // But there still may be other reduced locations (?)
                    continue;
                }

                // reduced to some other location
                // replace the old location
                for (name, reduced_location) in reduced_locations.iter() {
                    println!(
                        "\tReduced for {name}:\n\tFrom {search_location:?} to {reduced_location:?}"
                    );
                }
                new_search_locations_by_name.extend(reduced_locations.into_iter());
            }

            if !new_search_locations_by_name.is_empty() || concrete_location.is_some() {
                locations.get_mut(&name).unwrap().clear();
                // Restore old locations
                locations
                    .get_mut(&name)
                    .unwrap()
                    .extend(unchanged_search_locations);
                // Update locations
                for (name, location) in new_search_locations_by_name {
                    let locations = locations.get_mut(&name).unwrap();
                    if !locations.contains(&location) {
                        println!("New location for {name} - {location:?}");
                        found_something = true;
                        locations.push(location);
                    } else {
                        println!("Duplicate: {name} - {location:?}");
                    }
                }

                if let Some(concrete_location) = concrete_location {
                    *locations.get_mut(&name).unwrap() = vec![concrete_location];
                }
            } else {
                println!("Couldn't reduce any location for {name}");
            }
        }

        // Within: reduce or duplicate same
        for &name in names.iter() {
            // let mut reduced_within_locations: Vec<Location> = Vec::new();
            // TODO borrow checker
            let self_locations = locations.get(&name).unwrap().clone();

            // println!("About to reduce within");
            for i in 0..self_locations.len() {
                for j in i + 1..self_locations.len() {
                    match (self_locations[i], self_locations[j]) {
                        (
                            Location::From(from1_name, from1_vec2),
                            Location::From(from2_name, from2_vec2),
                        ) => {
                            let (same_name1, same_name2) = if from1_vec2 == from2_vec2 {
                                (from1_name, from2_name)
                            } else {
                                continue;
                            };

                            let locations1_clone = locations.get(&same_name1).unwrap().clone();
                            let locations2_clone = locations.get(&same_name2).unwrap().clone();

                            let locations1 = locations.get_mut(&same_name1).unwrap();
                            for location in locations2_clone {
                                if !locations1.contains(&location) {
                                    println!(
                                        "From: found same location for {same_name1} - {location:?}"
                                    );
                                    found_something = true;
                                    locations1.push(location);
                                }
                            }

                            let locations2 = locations.get_mut(&same_name2).unwrap();
                            for location in locations1_clone {
                                if !locations2.contains(&location) {
                                    println!(
                                        "From: found same location for {same_name2} - {location:?}"
                                    );
                                    found_something = true;
                                    locations2.push(location);
                                }
                            }
                        }
                        (
                            Location::Between(between1_name1, between1_name2),
                            Location::Between(between2_name1, between2_name2),
                        ) => {
                            let (same_name1, same_name2) = if between1_name1 == between2_name1 {
                                (between1_name2, between2_name2)
                            } else if between1_name2 == between2_name2 {
                                (between1_name1, between2_name1)
                            } else if between1_name1 == between2_name2 {
                                (between1_name2, between2_name1)
                            } else if between1_name2 == between2_name1 {
                                (between1_name1, between2_name2)
                            } else {
                                continue;
                            };

                            let locations1_clone = locations.get(&same_name1).unwrap().clone();
                            let locations2_clone = locations.get(&same_name2).unwrap().clone();

                            let locations1 = locations.get_mut(&same_name1).unwrap();
                            for location in locations2_clone {
                                if !locations1.contains(&location) {
                                    println!(
                                        "Between: found same location for {same_name1} - {location:?}"
                                    );
                                    found_something = true;
                                    locations1.push(location);
                                }
                            }

                            let locations2 = locations.get_mut(&same_name2).unwrap();
                            for location in locations1_clone {
                                if !locations2.contains(&location) {
                                    println!(
                                        "Between: found same location for {same_name2} - {location:?}"
                                    );
                                    found_something = true;
                                    locations2.push(location);
                                }
                            }
                        }
                        (
                            Location::BetweenRev(between1_name1, between1_name2),
                            Location::BetweenRev(between2_name1, between2_name2),
                        ) => {
                            let (same_name1, same_name2) = if between1_name1 == between2_name1 {
                                (between1_name2, between2_name2)
                            } else if between1_name2 == between2_name2 {
                                (between1_name1, between2_name1)
                            // } else if between1_name1 == between2_name2 {
                            //     (between1_name2, between2_name1)
                            // } else if between1_name2 == between2_name1 {
                            //     (between1_name1, between2_name2)
                            } else {
                                continue;
                            };

                            let locations1_clone = locations.get(&same_name1).unwrap().clone();
                            let locations2_clone = locations.get(&same_name2).unwrap().clone();

                            let locations1 = locations.get_mut(&same_name1).unwrap();
                            for location in locations2_clone {
                                if !locations1.contains(&location) {
                                    println!(
                                        "BetweenRev: found same location for {same_name1} - {location:?}"
                                    );
                                    found_something = true;
                                    locations1.push(location);
                                }
                            }

                            let locations2 = locations.get_mut(&same_name2).unwrap();
                            for location in locations1_clone {
                                if !locations2.contains(&location) {
                                    println!(
                                        "BetweenRev: found same location for {same_name2} - {location:?}"
                                    );
                                    found_something = true;
                                    locations2.push(location);
                                }
                            }
                        }
                        (
                            Location::BetweenOneKnown(between1_name, between1_vec2),
                            Location::BetweenOneKnown(between2_name, between2_vec2),
                        )
                        | (
                            Location::BetweenOneKnownRev(between1_name, between1_vec2),
                            Location::BetweenOneKnownRev(between2_name, between2_vec2),
                        )
                        | (
                            Location::BetweenRevOneKnown(between1_name, between1_vec2),
                            Location::BetweenRevOneKnown(between2_name, between2_vec2),
                        ) => {
                            let (same_name1, same_name2) = if between1_vec2 == between2_vec2 {
                                (between1_name, between2_name)
                            } else {
                                continue;
                            };

                            let locations1_clone = locations.get(&same_name1).unwrap().clone();
                            let locations2_clone = locations.get(&same_name2).unwrap().clone();

                            let locations1 = locations.get_mut(&same_name1).unwrap();
                            for location in locations2_clone {
                                if !locations1.contains(&location) {
                                    println!(
                                        "Between(Rev)OneKnown(Rev): found same location for {same_name1} - {location:?}"
                                    );
                                    found_something = true;
                                    locations1.push(location);
                                }
                            }

                            let locations2 = locations.get_mut(&same_name2).unwrap();
                            for location in locations1_clone {
                                if !locations2.contains(&location) {
                                    println!(
                                        "Between(Rev)OneKnown(Rev): found same location for {same_name2} - {location:?}"
                                    );
                                    found_something = true;
                                    locations2.push(location);
                                }
                            }
                        }
                        (
                            Location::From(from_name, from_vec2),
                            Location::BetweenOneKnown(between_name, between_vec2),
                        )
                        | (
                            Location::BetweenOneKnown(between_name, between_vec2),
                            Location::From(from_name, from_vec2),
                        ) => {
                            if from_name == between_name {
                                println!("Reduced within");
                                *locations.get_mut(&from_name).unwrap() =
                                    vec![Location::At(between_vec2 - from_vec2 * 2)]
                            }
                        }
                        (
                            Location::From(from_name, from_vec2),
                            Location::BetweenOneKnownRev(between_name, between_vec2),
                        )
                        | (
                            Location::BetweenOneKnownRev(between_name, between_vec2),
                            Location::From(from_name, from_vec2),
                        ) => {
                            if from_name == between_name {
                                println!("Reduced within");
                                *locations.get_mut(&from_name).unwrap() =
                                    vec![Location::At(between_vec2 + from_vec2)]
                            }
                        }
                        (
                            Location::From(from_name, from_vec2),
                            Location::BetweenRevOneKnown(between_name, between_vec2),
                        )
                        | (
                            Location::BetweenRevOneKnown(between_name, between_vec2),
                            Location::From(from_name, from_vec2),
                        ) => {
                            if from_name == between_name {
                                println!("Reduced within");
                                *locations.get_mut(&from_name).unwrap() =
                                    vec![Location::At((between_vec2 * 2 - from_vec2) / 2)]
                            }
                        }
                        (
                            Location::BetweenOneKnown(between_name, between_vec2),
                            Location::BetweenOneKnownRev(between_rev_name, between_rev_vec2),
                        )
                        | (
                            Location::BetweenOneKnownRev(between_rev_name, between_rev_vec2),
                            Location::BetweenOneKnown(between_name, between_vec2),
                        ) => {
                            if between_name == between_rev_name {
                                println!("Reduced within");
                                *locations.get_mut(&between_name).unwrap() =
                                    vec![Location::At((between_vec2 + between_rev_vec2 * 2) / 3)]
                            }
                        }
                        (
                            Location::BetweenOneKnown(between_name, between_vec2),
                            Location::BetweenRevOneKnown(between_rev_name, between_rev_vec2),
                        )
                        | (
                            Location::BetweenRevOneKnown(between_rev_name, between_rev_vec2),
                            Location::BetweenOneKnown(between_name, between_vec2),
                        ) => {
                            if between_name == between_rev_name {
                                println!("Reduced within");
                                *locations.get_mut(&between_name).unwrap() =
                                    vec![Location::At((between_rev_vec2 * 4 - between_vec2) / 3)]
                            }
                        }
                        // NOTE same reduction as BetweenOneKnown and BetweenOneKnownRev
                        (
                            Location::BetweenOneKnownRev(
                                between_one_rev_name,
                                between_one_rev_vec2,
                            ),
                            Location::BetweenRevOneKnown(
                                betveen_rev_one_name,
                                betveen_rev_one_vec2,
                            ),
                        )
                        | (
                            Location::BetweenRevOneKnown(
                                betveen_rev_one_name,
                                betveen_rev_one_vec2,
                            ),
                            Location::BetweenOneKnownRev(
                                between_one_rev_name,
                                between_one_rev_vec2,
                            ),
                        ) => {
                            if between_one_rev_name == betveen_rev_one_name {
                                println!("Reduced within");
                                *locations.get_mut(&between_one_rev_name).unwrap() =
                                    vec![Location::At(
                                        (betveen_rev_one_vec2 * 2 + between_one_rev_vec2) / 3,
                                    )]
                            }
                        }
                        _ => continue,
                    }
                }
            }
        }

        if !found_something {
            break;
        }
    }

    let Location::At(barrel_vec2) = locations.get(&barrel).unwrap()[0] else {
        let mut location_at_count = 0;
        for (name, locations) in locations.iter() {
            if matches!(locations[0], Location::At(_)) {
                location_at_count += 1;
            }
            println!("{name:?} - {locations:?}");
        }

        println!("Location::At Count: {location_at_count}");
        panic!();
    };

    println!("Found X in {full_passes} passes");

    // for (name, locations) in locations.iter() {
    //     println!("{name:?} - {locations:?}");
    // }

    // format!("{},{}", location.x, location.y)
    format!("{},{}", barrel_vec2.x, barrel_vec2.y)
    // String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
}
