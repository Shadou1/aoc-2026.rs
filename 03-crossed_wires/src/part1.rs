pub fn solution(input: &str) -> u32 {
    let map: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.bytes().map(|byte| matches!(byte, b'#')).collect())
        .collect();

    let map_size = map.len();
    let mut squares = 0;
    for y in 0..map_size {
        for x in 0..map_size {
            if !map[y][x] {
                continue;
            }
            for step in 1..(map_size - y).min(map_size - x) {
                if map[y + step][x + step] && map[y][x + step] && map[y + step][x] {
                    squares += 1;
                }
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use super::*;
}
