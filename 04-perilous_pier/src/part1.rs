use crate::{Barcode, Color};

pub fn solution_bits(input: &str) -> u32 {
    let mut min_required_instructions = 0;

    for barcode in input.lines().map(|line| line.as_bytes()) {
        for repeating_instruction_len in 1..=barcode.len() {
        }
    }

    min_required_instructions as u32
}

pub fn solution(input: &str) -> u32 {
    let mut min_required_instructions = 0;

    for barcode in input.lines().map(|line| {
        Barcode::new(line.bytes().map(|byte| match byte {
            b'?' => Color::Any,
            b => Color::Some(b),
        }))
    }) {
        for repeating_instruction_len in 1..=barcode.instructions.len() {
            let repeating_instruction = &barcode.instructions[..repeating_instruction_len];
            if barcode.is_repeating(repeating_instruction) {
                min_required_instructions += repeating_instruction.len();
                break;
            }
        }
    }

    min_required_instructions as u32
}

#[cfg(test)]
mod tests {
    use super::*;
}
