fn distance(from: usize, to: usize) -> usize {
    if to > from {
        to - from
    } else {
        6 + to - from
    }
}

pub fn get_part_one(input: &str) -> Result<usize, String> {
    let colors = input
        .trim()
        .bytes()
        .map(|b| match b {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => unreachable!(),
        })
        .collect::<Vec<_>>();

    Ok(colors
        .array_windows()
        .fold(distance(0, colors[0]), |total, &[from, to]| {
            total + distance(from, to)
        }))
}

pub fn get_part_two(_input: &str) -> Result<usize, String> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(Ok(16), get_part_one("obbvb"));
        assert_eq!(Ok(11), get_part_one("roygbv"));
        assert_eq!(Ok(30), get_part_one("vbgyor"));
        assert_eq!(Ok(35), get_part_one("vvvvvv"));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Ok(2), get_part_two(""));
    }
}
