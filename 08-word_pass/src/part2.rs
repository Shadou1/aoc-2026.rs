pub fn solution(input: &str) -> String {
    let mut lines = input.lines();
    let seed = &lines.next().unwrap()[6..];
    let mut password_start: usize = lines.next().unwrap()[16..].parse().unwrap();
    let password_length: usize = lines.next().unwrap()[17..].parse().unwrap();

    password_start += 100000000000000;

    let mut password: Vec<u8> = seed.bytes().collect();
    let mut password_len = password.len();
    for step in 0..usize::MAX {
        password_len += step + 1;
        if password_len >= password_start + password_length {
            println!("Reached password in {step} steps");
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
