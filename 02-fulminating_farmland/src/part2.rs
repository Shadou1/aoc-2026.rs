pub fn solution(input: &str) -> u32 {
    let counts = input.trim().bytes().fold([0; 6], |mut counts, color| {
        counts[match color {
            b'r' => 0,
            b'o' => 5,
            b'y' => 4,
            b'g' => 3,
            b'b' => 2,
            b'v' => 1,
            _ => panic!(),
        }] += 1;
        counts
    });

    let mut max_distance = 0;
    let mut subtraction = 1;

    for count in counts {
        if count == 0 {
            subtraction += 1;
            continue;
        }
        max_distance += (count * 6) - subtraction;
        subtraction = 1;
    }

    max_distance + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    // roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv

    #[test]
    fn one_color() {
        let input = "rrr";
        let result = solution(input);
        let expected = 6 + 6 + 6;
        assert_eq!(result, expected);

        let input = "ooo";
        let result = solution(input);
        let expected = 1 + 6 + 6;
        assert_eq!(result, expected);

        let input = "yyy";
        let result = solution(input);
        let expected = 2 + 6 + 6;
        assert_eq!(result, expected);

        let input = "ggg";
        let result = solution(input);
        let expected = 3 + 6 + 6;
        assert_eq!(result, expected);

        let input = "bbb";
        let result = solution(input);
        let expected = 4 + 6 + 6;
        assert_eq!(result, expected);

        let input = "vvv";
        let result = solution(input);
        let expected = 5 + 6 + 6;
        assert_eq!(result, expected);
    }

    #[test]
    fn test_no_red_no_green() {
        let input = "ovyyb";
        let result = solution(input);
        let expected = 5 + 5 + 4 + 6 + 5;
        assert_eq!(result, expected);
    }

    #[test]
    fn test_no_red_no_yellow_no_blue() {
        let input = "oogvg";
        let result = solution(input);
        let expected = 5 + 4 + 6 + 4 + 6;
        assert_eq!(result, expected);
    }
}
