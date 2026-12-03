use std::ops::Add;

#[derive(PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy, Debug)]
struct Position {
    x: i32,
    y: i32,
}

impl Add for Position {
    type Output = Position;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

pub fn solution(input: &str) -> u32 {
    let map: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.bytes().map(|byte| matches!(byte, b'#')).collect())
        .collect();
    let map_size = map.len() as i32;
    let mut trees_in_order: Vec<Position> = Vec::new();
    for (y, line) in input.lines().enumerate() {
        for (x, tile) in line.bytes().enumerate() {
            if tile == b'#' {
                let tree = Position {
                    x: x as i32,
                    y: y as i32,
                };
                trees_in_order.push(tree);
            }
        }
    }

    let mut squares_count = 0;
    // Consider squares from two position combinations
    for (i1, tree1) in trees_in_order.iter().enumerate() {
        for tree2 in trees_in_order.iter().skip(i1 + 1) {
            if !(tree1.x < tree2.x) {
                // positions where
                // tree1.x == tree2.x or where tree1.x > tree2.x
                // will already be checked.
                continue;
            }
            // tree1.y <= tree2.y is always true, when visiting trees in order
            // from top-left to bottom-right, as I do here
            let step = Position {
                x: tree1.y - tree2.y,
                y: tree2.x - tree1.x,
            };
            let tree3 = *tree1 + step;
            if tree3.x < 0 || tree3.x >= map_size || tree3.y < 0 || tree3.y >= map_size {
                continue;
            }
            let tree4 = *tree2 + step;
            if tree4.x < 0 || tree4.x >= map_size || tree4.y < 0 || tree4.y >= map_size {
                continue;
            }
            // most expensive operation
            if map[tree3.y as usize][tree3.x as usize] && map[tree4.y as usize][tree4.x as usize] {
                squares_count += 1;
            }
        }
    }

    squares_count
}

#[cfg(test)]
mod tests {
    use super::*;
}
