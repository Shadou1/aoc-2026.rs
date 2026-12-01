use std::collections::HashMap;

pub fn set_smallest<const N: usize>(counts: &mut [(u32, u32); N], id: u32, count: u32) {
    for i in 0..N {
        if count < counts[i].1 {
            for j in (i + 1..N).rev() {
                counts[j] = counts[j - 1];
            }
            counts[i].0 = id;
            counts[i].1 = count;
            return;
        }
    }
}

pub fn solution(input: &str) -> u32 {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    input
        .lines()
        .map(|line| line.parse::<u32>().unwrap())
        .for_each(|id| {
            counts
                .entry(id)
                .and_modify(|count| *count += 1)
                .or_insert(1);
        });

    counts
        .iter()
        .fold(
            [(0, u32::MAX), (0, u32::MAX), (0, u32::MAX)],
            |mut counts, (&id, &count)| {
                set_smallest(&mut counts, id, count);
                counts
            },
        )
        .into_iter()
        .map(|(id, _count)| id)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;
}
