pub fn solution(input: &str) -> String {
    let mut lines = input.lines();
    let seed = &lines.next().unwrap()[6..];
    let password_start: usize = lines.next().unwrap()[16..].parse().unwrap();
    let password_length: usize = lines.next().unwrap()[17..].parse().unwrap();

    let mut password: Vec<u8> = seed.bytes().collect();
    for step in 0..usize::MAX {
        password.extend_from_within(step..=step + step);
        let password_len = password.len();
        password[password_len - step - 1..].reverse();
        if password.len() >= password_start + password_length {
            break;
        }
    }

    String::from_utf8_lossy(&password[password_start - 1..password_start - 1 + password_length])
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
}
