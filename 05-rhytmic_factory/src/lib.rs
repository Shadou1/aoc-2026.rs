use itertools::Itertools;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub enum Button {
    Add(u32),
    Mul(u32),
    Div(u32),
    Rep(u32, u32),
    Oct,
    Bksp,
    Nop,
}

impl Button {
    pub fn from_str(button: &str) -> Self {
        if button.len() >= 4 {
            match &button[2..=3] {
                "->" => {
                    return Button::Rep(
                        button[1..=1].parse().unwrap(),
                        button[4..=4].parse().unwrap(),
                    );
                }
                "ct" => return Button::Oct,
                "ks" => return Button::Bksp,
                _ => (),
            };
        }
        match &button[1..=1] {
            "*" => Button::Mul(button[2..=2].parse().unwrap()),
            "/" => Button::Div(button[2..=2].parse().unwrap()),
            num => Button::Add(num.parse().unwrap()),
        }
    }

    pub fn press(&self, value: u32) -> u32 {
        match self {
            Button::Add(num) => value * 10 + num,
            Button::Mul(num) => value * num,
            Button::Div(num) => value / num,
            &Button::Rep(digit1, digit2) => {
                if value == 0 {
                    if digit1 == 0 { return digit2 } else { return 0 }
                }

                let mut num = 0;
                let mut index = 1;
                for _i in 0..(value.ilog10() + 1) {
                    let digit = match (value / index) % 10 {
                        d if d == digit1 => digit2,
                        d => d,
                    };
                    num += digit * index;
                    index *= 10;
                }

                num
            }
            Button::Oct => {
                if value == 0 {
                    return 0;
                }

                let mut value = value;
                let mut num = 0;
                let mut index = 1;

                while value != 0 {
                    num += (value % 8) * index;
                    value /= 8;
                    index *= 10;
                }

                num
            }
            Button::Bksp => value / 10,
            Button::Nop => value,
        }
    }

    pub fn unpress(&self, value: u32) -> Vec<u32> {
        match self {
            Button::Add(num) => {
                if value % 10 == *num {
                    vec![value / 10]
                } else {
                    vec![]
                }
            }
            Button::Mul(num) => {
                if value.is_multiple_of(*num) {
                    vec![value / num]
                } else {
                    vec![]
                }
            }
            Button::Div(num) => (value * num..((value + 1) * num)).collect(),
            // TODO slow operation
            Button::Rep(digit1, digit2) => {
                let value_str = value.to_string();
                let digit1_str = digit1.to_string();
                let digit2_str = digit2.to_string();
                if value_str.contains(&digit1_str) {
                    // Impossible unpress:
                    // digit1 left in value, even though it was replaced
                    vec![]
                } else {
                    let mut unpressed_values = Vec::new();
                    let digit2_indices: Vec<(usize, &str)> =
                        value_str.match_indices(&digit2_str).collect();
                    for replace_n in 1..=digit2_indices.len() {
                        for replace_indexes in digit2_indices.iter().combinations(replace_n) {
                            let mut unpressed_value = value_str.clone();
                            for (index, _) in replace_indexes {
                                unpressed_value.replace_range(index..=index, &digit1_str);
                            }
                            let unpressed_value: u32 = unpressed_value.parse().unwrap();
                            // TODO extract
                            let unpressed_value_len = if unpressed_value == 0 {
                                1
                            } else {
                                unpressed_value.ilog10() + 1
                            };
                            if unpressed_value_len == value_str.len() as u32 {
                                unpressed_values.push(unpressed_value);
                            } else {
                                // Impossible unpress (only possible with 0->N instruction)
                                // turning single zero into multiple non-zeroes
                                // or turning non-existent leading zeroes into non-zeroes
                            }
                        }
                    }
                    unpressed_values
                }
            }
            // TODO slow operation
            Button::Oct => {
                let value_in_dec = u32::from_str_radix(&value.to_string(), 8);
                if let Ok(value_in_dec) = value_in_dec {
                    vec![value_in_dec]
                } else {
                    // Impossible unpress:
                    // value contained digits 8 or 9
                    vec![]
                }
            }
            Button::Bksp => (0..=9).map(|digit| value * 10 + digit).collect(),
            Button::Nop => vec![value],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_press() {
        let num = 16;
        assert_eq!(Button::Add(6).press(num), 166);
        assert_eq!(Button::Add(5).press(num), 165);

        let num = 20;
        assert_eq!(Button::Mul(5).press(num), 100);
        assert_eq!(Button::Mul(10).press(num), 200);
        assert_eq!(Button::Mul(9).press(num), 180);

        let num = 3;
        assert_eq!(Button::Div(3).press(num), 1);
        assert_eq!(Button::Div(4).press(num), 0);

        let num = 338;
        assert_eq!(Button::Rep(2, 8).press(num), 338);
        assert_eq!(Button::Rep(3, 8).press(num), 888);
        assert_eq!(Button::Rep(8, 3).press(num), 333);

        let num = 337;
        assert_eq!(Button::Oct.press(num), 521);
        assert_eq!(Button::Oct.press(521), 1011);
        assert_eq!(Button::Oct.press(1011), 1763);

        let num = 337;
        assert_eq!(Button::Bksp.press(num), 33);
    }

    #[test]
    fn test_unpress() {
        let num = 16;
        assert_eq!(Button::Add(6).unpress(num), vec![1]);
        assert_eq!(Button::Add(5).unpress(num), vec![]);

        let num = 20;
        assert_eq!(Button::Mul(5).unpress(num), vec![4]);
        assert_eq!(Button::Mul(10).unpress(num), vec![2]);
        assert_eq!(Button::Mul(9).unpress(num), vec![]);

        let num = 3;
        assert_eq!(Button::Div(3).unpress(num), vec![9, 10, 11]);
        assert_eq!(Button::Div(4).unpress(num), vec![12, 13, 14, 15]);

        let num = 338;
        assert_eq!(Button::Rep(2, 8).unpress(num), vec![332]);
        assert_eq!(Button::Rep(2, 3).unpress(num), vec![238, 328, 228]);

        let num = 337;
        assert_eq!(Button::Oct.unpress(num), vec![223]);
        assert_eq!(Button::Oct.unpress(223), vec![147]);
        assert_eq!(Button::Oct.unpress(147), vec![103]);

        let num = 337;
        assert_eq!(
            Button::Bksp.unpress(num),
            vec![3370, 3371, 3372, 3373, 3374, 3375, 3376, 3377, 3378, 3379]
        );
    }

    #[test]
    fn test_unpress_edge() {
        let num = 8990;
        assert_eq!(Button::Add(9).unpress(num), vec![]);
        assert_eq!(Button::Mul(9).unpress(num), vec![]);
        assert_eq!(Button::Div(2).unpress(num), vec![17980, 17981]);
        assert_eq!(Button::Rep(1, 9).unpress(num), vec![8190, 8910, 8110]);
        assert_eq!(Button::Oct.unpress(num), vec![]);
        assert_eq!(
            Button::Bksp.unpress(num),
            vec![
                89900, 89901, 89902, 89903, 89904, 89905, 89906, 89907, 89908, 89909
            ]
        );
    }

    #[test]
    fn test_unpress_replace() {
        assert_eq!(Button::Rep(0, 5).unpress(507), vec![]);
        assert_eq!(Button::Rep(1, 5).unpress(507), vec![107]);
    }

    #[test]
    fn test_unpress_replace_impossible() {
        assert_eq!(Button::Rep(1, 9).unpress(19), vec![]);
        assert_eq!(Button::Rep(3, 8).unpress(338), vec![]);
        assert_eq!(Button::Rep(1, 9).unpress(1596), vec![]);

        assert_eq!(Button::Rep(0, 8).unpress(888), vec![808, 880, 800]);
        assert_eq!(Button::Rep(0, 8).unpress(8), vec![0]);
        assert_eq!(Button::Rep(0, 8).unpress(8883), vec![8083, 8803, 8003]);
        assert_eq!(
            Button::Rep(1, 8).unpress(8883),
            vec![1883, 8183, 8813, 1183, 1813, 8113, 1113]
        );
    }

    #[test]
    fn test_unpress_zero() {
        let num = 6;
        assert_eq!(Button::Add(6).unpress(num), vec![0]);

        // Impossible to get to 0 from un_multiplying
        // Mul on 0 doesn't do anything

        // Impossible to get to 0 from un_dividing
        // Div on 0 doesn't do anything

        assert_eq!(Button::Rep(0, 6).unpress(num), vec![0]);

        // Impossible to get to 0 from un_oct
        // Oct on 0 doesn't do anything

        // Impossible to get to 0 from un_backspacing
        // Bksp on 0 doesn't do anything
    }
}
