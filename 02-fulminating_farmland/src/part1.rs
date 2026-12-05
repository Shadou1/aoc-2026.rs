pub fn wat(b: &[u8]) -> usize {
    6 * b
        .chunks(255)
        .zip(b[1..].chunks(255))
        .fold((b[0] == b'r') as usize, |s, (p, c)| {
            s + p.iter().zip(c).fold(0u8, |a, (&p, &c)| {
                a + ((c.wrapping_mul(101) ^ 245) < (p ^ 26).wrapping_mul(99)) as u8
            }) as usize
        })
        + (38801460 >> (b[b.len() - 1] & 28) & 7)
}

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
