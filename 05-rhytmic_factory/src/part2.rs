use std::collections::HashSet;

use crate::Button;

pub fn can_unpress_value(
    value: u32,
    buttons: &[Button],
    can_unpress_values: &mut [bool],
    cant_unpress_values: &mut [bool],
    debug: bool,
) -> Vec<u32> {
    if can_unpress_values[value as usize] {
        return vec![value];
    }
    if cant_unpress_values[value as usize] {
        return vec![];
    }

    let mut checked_values: HashSet<u32> = HashSet::new();
    let mut prev_paths: Vec<(Vec<u32>, Vec<&Button>)> = vec![(vec![value], vec![])];

    loop {
        if debug {
            // println!();
            // println!("Checked values: {checked_values:?}");
            for (values, path) in prev_paths.iter() {
                // println!("Current paths: {values:?} {path:?}");
            }
        }

        if prev_paths.is_empty() {
            for value in checked_values.iter() {
                cant_unpress_values[*value as usize] = true;
            }
            return vec![];
        }

        let mut new_prev_paths: Vec<(Vec<u32>, Vec<&Button>)> = Vec::new();
        for (prev_values, prev_path) in prev_paths.into_iter() {
            let last_value = *prev_values.last().unwrap();
            checked_values.insert(last_value);

            if can_unpress_values[last_value as usize] {
                // println!("Already checked {last_value}");
                for value in prev_values.iter() {
                    can_unpress_values[*value as usize] = true;
                }
                return prev_values;
            }
            if cant_unpress_values[last_value as usize] {
                // println!("Already checked this path {last_value}");
                continue;
            }

            for button in buttons {
                let mut unpressed_values = button.unpress(last_value);
                // println!("Unpress: {button:?} - {unpressed_values:?}");

                unpressed_values.retain(|value| *value <= 9999);
                if unpressed_values.is_empty() {
                    // println!("Impossible: {prev_values:?} {prev_path:?} + {button:?}");
                    continue;
                }

                if unpressed_values.contains(&0) {
                    // Check that final path is valid
                    // println!("Path: {prev_path:?}, {button:?}");
                    // println!("Values: {prev_values:?}");
                    let mut check_value = 0;
                    check_value = button.press(check_value);
                    // println!("{button:?} {check_value}");
                    for button in prev_path.iter().rev() {
                        check_value = button.press(check_value);
                        // println!("{button:?} {check_value}");
                    }
                    assert_eq!(check_value, value);

                    for value in prev_values.iter() {
                        can_unpress_values[*value as usize] = true;
                    }
                    return prev_values;
                }

                new_prev_paths.extend(unpressed_values.into_iter().map(|value| {
                    let mut new_values = prev_values.clone();
                    new_values.push(value);
                    let mut new_path = prev_path.clone();
                    new_path.push(button);
                    (new_values, new_path)
                }));
            }

            // println!("New paths: {new_prev_paths:?}");
            // println!("Checked values: {checked_values:?}");
        }

        new_prev_paths.retain(|(values, path)| !checked_values.contains(values.last().unwrap()));
        prev_paths = new_prev_paths;
    }
}

pub fn solution(input: &str) -> u32 {
    let mut buttons: Vec<Button> = input.split_whitespace().map(Button::from_str).collect();

    let mut sum = 0;

    let mut can_unpress_values = vec![false; 10000];
    let mut cant_unpress_values = vec![false; 10000];
    let mut counted_values = vec![false; 10000];

    for i in (1..=9999).rev() {
        // println!("============\nChecking {i}\n============");

        if counted_values[i] {
            // println!("Already checked");
            continue;
        };

        let valid_values = can_unpress_value(
            i as u32,
            &buttons,
            &mut can_unpress_values,
            &mut cant_unpress_values,
            false,
        );
        if valid_values.is_empty() {
            // println!("{i} NOT OK");
            continue;
        }

        for valid in valid_values {
            if !counted_values[valid as usize] {
                counted_values[valid as usize] = true;
                sum += valid;
                // println!("{valid} OK");
            }
        }
    }

    sum
}

pub fn solution_bfs(input: &str) -> u32 {
    let mut buttons: Vec<Button> = input.split_whitespace().map(Button::from_str).collect();
    let mut visited = vec![false; 10000];
    let mut to_visit = vec![0];

    while !to_visit.is_empty() {
        let mut new_to_visit = vec![];
        for value in to_visit {
            if visited[value as usize] {
                continue;
            }
            visited[value as usize] = true;

            for button in buttons.iter() {
                let new_value = button.press(value);
                if new_value == value || new_value > 9999 || visited[new_value as usize] {
                    continue;
                }
                new_to_visit.push(new_value);
            }
        }
        to_visit = new_to_visit;
    }

    visited
        .iter()
        .enumerate()
        .filter_map(|(index, value)| if *value { Some(index) } else { None })
        .sum::<usize>() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
}
