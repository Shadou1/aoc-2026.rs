#![feature(test)]

extern crate test;

use std::{
    fs::{self},
    io::{self, Write},
};

use fulminating_farmland::part1;

fn main() {
    let input = include_str!("../../input.txt");
    let result = part1::solution(input);
    println!("{result:?}");

    let expected = 3756;
    if expected == 0 {
        io::stdout()
            .write_all("Write this result as expected? y/n\n".as_bytes())
            .unwrap();
        let mut answer = String::new();
        io::stdin().read_line(&mut answer).unwrap();
        if answer.starts_with("y") {
            let src_bin_part1 = fs::read_to_string("./src/bin/part1.rs").unwrap();
            let new_src_bin_part1 =
                src_bin_part1.replacen("let expected = 0", &format!("let expected = {result}"), 1);
            fs::write("./src/bin/part1.rs", new_src_bin_part1).unwrap();
        }
    }

    assert!(expected == 0 || result == expected);
}

#[cfg(test)]
mod tests {
    use super::*;
    use test::Bencher;

    #[test]
    fn test_input() {
        let input = include_str!("../../input-test-part1.txt");
        let result = part1::solution(input);
        let expected = 30;
        assert_eq!(result, expected);
    }

    #[bench]
    fn bench_solution(b: &mut Bencher) {
        let input = include_str!("../../input.txt");
        b.iter(|| part1::solution(input));
    }

    #[bench]
    fn bench_solution_wat(b: &mut Bencher) {
        let input = include_str!("../../input.txt");
        let bytes = input.trim().as_bytes();
        b.iter(|| part1::wat(bytes));
    }
}
