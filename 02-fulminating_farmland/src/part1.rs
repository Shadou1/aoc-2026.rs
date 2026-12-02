pub fn solution(input: &str) -> u32 {
    let mut distance = 0;
    let mut position = 0;

    for color in input.trim().bytes() {
        let mut step = match color {
            b'r' => 6 - position,
            b'o' => (7 - position) % 6,
            b'y' => (8 - position) % 6,
            b'g' => (9 - position) % 6,
            b'b' => (10 - position) % 6,
            b'v' => (11 - position) % 6,
            _ => panic!(),
        };
        if step == 0 {
            step = 6;
        }

        distance += step;
        position = (position + step) % 6;
    }

    distance
}

#[cfg(test)]
mod tests {
    use super::*;
}
