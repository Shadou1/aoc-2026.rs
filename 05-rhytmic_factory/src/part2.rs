use std::{collections::HashSet, io};

use itertools::Itertools;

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

        // check that paths so far are valid
        for (values, path) in new_prev_paths.iter() {
            // println!("Path: {path:?}");
            // println!("Values: {values:?}");
            let mut check_value = *values.last().unwrap();
            for (button, value) in path
                .iter()
                .rev()
                .zip(values[0..values.len() - 1].iter().rev())
            {
                check_value = button.press(check_value);
                assert_eq!(check_value, *value);
                // println!("{button:?} {check_value}");
            }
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

    // let values = can_unpress_value(
    //     2842,
    //     &buttons,
    //     &mut can_unpress_values,
    //     &mut cant_unpress_values,
    //     true,
    // );
    // println!("{values:?}");

    // let problem_nums = [
    //     2842, 6148, 2910, 6080, 2912, 6078, 3192, 5798, 3408, 5582, 3912, 5078, 4182, 4808, 4183,
    //     4807, 4282, 4708, 4408, 4582, 1596, 1956, 5438, 1920, 2842, 4228, 1956, 2841, 4193, 1956,
    //     2842, 4192, 1956, 2843, 4191, 1956, 3192, 3842, 1956, 3193, 3841, 1958, 2840, 4192, 1958,
    //     2841, 4191, 1958, 2842, 4190, 1958, 2941, 4091, 1958, 3191, 3841, 1958, 3192, 3840, 2091,
    //     2591, 4308, 2091, 2841, 4058, 2091, 2891, 4008, 2291, 3291, 3408, 2591, 2941, 3458, 2591,
    //     2991, 3408, 1596, 2190, 2291, 2913,
    // ]
    // .iter()
    // .unique();
    //
    // for num in problem_nums {
    //     println!("\nProblem: {num}");
    //     let mut can_unpress_values = vec![false; 10000];
    //     let mut cant_unpress_values = vec![false; 10000];
    //     let values = can_unpress_value(
    //         *num,
    //         &buttons,
    //         &mut can_unpress_values,
    //         &mut cant_unpress_values,
    //         true,
    //     );
    //     let mut buf = String::new();
    //     io::stdin().read_line(&mut buf);
    // }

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
            // can_unpress_values[i] = true;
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

        // println!(
            // "Can: {}",
            // can_unpress_values.iter().filter(|value| **value).count()
        // );
        // println!(
            // "Cant: {}",
            // cant_unpress_values.iter().filter(|value| **value).count()
        // );
    }

    // println!("Could unpress:");
    for i in (1..=9999) {
        if counted_values[i] {
            // println!("{i}");
        }
    }

    // println!("Couldn't unpress:");
    for i in (1..=9999) {
        // let mut buf = String::new();
        if !counted_values[i] {
            // println!("\nNum: {i}");
            let mut can_unpress_values = vec![false; 10000];
            let mut cant_unpress_values = vec![false; 10000];
            let valid_values = can_unpress_value(
                i as u32,
                &buttons,
                &mut can_unpress_values,
                &mut cant_unpress_values,
                true,
            );
            assert!(valid_values.is_empty());
            // io::stdin().read_line(&mut buf);
        }
    }

    sum
}

pub fn solution_problem(input: &str, problem: &str) {
    // let mut buttons: Vec<Button> = input.split_whitespace().map(Button::from_str).collect();
    let mut problem_nums: Vec<u32> = problem.lines().map(|line| line.parse().unwrap()).collect();
    let upper_limit = problem_nums.iter().position(|num| *num >= 8990).unwrap();

    for i in 5..=5 {
        problem_nums[0..upper_limit]
            .iter()
            .combinations(i)
            .for_each(|combination| {
                if combination.iter().copied().sum::<u32>() == 8990 {
                    // println!("{combination:?}");
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
