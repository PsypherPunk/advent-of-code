fn find_cycle(barcode: &[u8]) -> usize {
    (1..barcode.len())
        .find(|&i| {
            (0..i).all(|offset| {
                let representative = barcode
                    .iter()
                    .skip(offset)
                    .step_by(i)
                    .find(|&&b| b != b'?')
                    .copied();

                match representative {
                    Some(color) => barcode
                        .iter()
                        .skip(offset)
                        .step_by(i)
                        .all(|&b| b == b'?' || b == color),
                    None => true,
                }
            })
        })
        .unwrap_or(barcode.len())
}

pub fn get_part_one(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|line| find_cycle(line.as_bytes()))
        .sum()
}

pub fn get_part_two(_input: &str) -> Result<usize, String> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(input = {
        "rgbrgbrgbr",
        "o??v???y",
        "??bg?v??",
        "??b?????",
        "???",
        r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#,
    }, expected = {
        3,
        5,
        4,
        1,
        1,
        16,
    })]
    fn test_part_one(input: &str, expected: usize) {
        assert_eq!(expected, get_part_one(input));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Ok(2), get_part_two(""));
    }
}
