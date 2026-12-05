use std::collections::HashSet;

use crate::Button;

pub fn permutations<const N: usize, T>(items: &[T]) -> Vec<[&T; N]> {
    let permutations_count = items.len().pow(N as u32);
    let mut permutations = Vec::with_capacity(permutations_count);

    let mut indexes = [0; N];
    for _i in 0..permutations_count {
        permutations.push(indexes.map(|i| &items[i]));

        for index in indexes.iter_mut() {
            *index += 1;
            if *index == items.len() {
                *index = 0;
            } else {
                break;
            }
        }
    }

    permutations
}

pub fn solution(input: &str) -> u32 {
    let mut buttons: Vec<Button> = input.split_whitespace().map(Button::from_str).collect();
    buttons.push(Button::Nop);
    let button_permutations = permutations::<3, _>(&buttons);
    let mut numbers: HashSet<u32> = HashSet::new();
    let mut sum = 0;

    for permutation in button_permutations {
        // print!("{permutation:?} ");
        let mut value = 0;
        for button in permutation {
            value = button.press(value);
        }
        // println!("{value}");
        numbers.insert(value);
        sum += value;
    }

    // sum
    let mut numbers_sorted: Vec<u32> = numbers.iter().copied().collect();
    numbers_sorted.sort();
    // println!("{numbers_sorted:?}");
    numbers.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permutations2() {
        let input = vec![1, 2, 3];
        let expected = vec![
            [&1, &1],
            [&2, &1],
            [&3, &1],
            [&1, &2],
            [&2, &2],
            [&3, &2],
            [&1, &3],
            [&2, &3],
            [&3, &3],
        ];
        assert_eq!(permutations::<2, _>(&input), expected);
    }
}
