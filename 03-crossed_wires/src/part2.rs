use std::{collections::HashSet, ops::Add};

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
    let mut trees: HashSet<Position> = HashSet::new();
    let mut trees_in_order: Vec<Position> = Vec::new();
    for (y, line) in input.lines().enumerate() {
        for (x, tile) in line.bytes().enumerate() {
            if tile == b'#' {
                let tree = Position {
                    x: x as i32,
                    y: y as i32,
                };
                trees.insert(tree);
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
            let tree4 = *tree2 + step;
            // most expensive operation
            if trees.contains(&tree3) && trees.contains(&tree4) {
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
