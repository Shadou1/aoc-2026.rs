pub mod part1;
pub mod part2;

#[derive(Clone, Copy, Debug)]
pub enum Color {
    Some(u8),
    Any,
}

pub struct Barcode {
    instructions: Vec<Color>,
}

impl Barcode {
    pub fn new(colors: impl Iterator<Item = Color>) -> Self {
        Self {
            instructions: colors.collect(),
        }
    }
    pub fn is_repeating(&self, colors: &[Color]) -> bool {
        let mut repeating_instructions: Vec<Color> = colors.to_vec();

        for i in (0..self.instructions.len()).step_by(repeating_instructions.len()) {
            let self_instructions_slice = &self.instructions
                [i..(i + repeating_instructions.len()).min(self.instructions.len())];

            for (color_self, color_repeating) in self_instructions_slice
                .iter()
                .zip(repeating_instructions.iter_mut())
            {
                match (color_self, &color_repeating) {
                    (Color::Some(color_self), Color::Some(color_repeating)) => {
                        if color_self != color_repeating {
                            return false;
                        }
                    }
                    (Color::Some(color_self), Color::Any) => {
                        // Make ? in repeating instruction a real color
                        *color_repeating = Color::Some(*color_self);
                        continue;
                    }
                    (Color::Any, Color::Some(_)) => continue,
                    (Color::Any, Color::Any) => continue,
                }
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
