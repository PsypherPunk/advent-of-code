use std::iter::successors;

peg::parser! {
    grammar input_parser() for str {
        rule _() = [' ' | '\t' | '\r' | '\n']*

        rule number() -> usize
            = n:$(['0'..='9']+) {? n.parse().or(Err("invalid integer")) }

        rule word() -> &'input str
            = $([^ ' ' | '\t' | '\r' | '\n']+)

        pub rule input() -> (&'input str, usize, usize)
            = "Seed:" _ seed:word() _
              "Password start:" _ start:number() _
              "Password length:" _ length:number() _
              { (seed, start, length) }
    }
}

fn letter(seed: &[u8], p: usize) -> u8 {
    let s = seed.len();
    let p = successors(Some(p), |&p| {
        (p >= s).then(|| {
            let q = p - s;
            let k = ((8 * q + 1).isqrt() - 1) / 2;
            k * (k + 5) / 2 - q
        })
    })
    .last()
    .expect("successors always yields the starting position");

    seed[p]
}

pub fn get_part_one(input: &str) -> Result<String, String> {
    let (seed, start, length) = input_parser::input(input).map_err(|e| e.to_string())?;
    let seed = seed.as_bytes();

    let bytes: Vec<u8> = (start - 1..start - 1 + length)
        .map(|p| letter(seed, p))
        .collect();

    String::from_utf8(bytes).map_err(|e| e.to_string())
}

pub fn get_part_two(input: &str) -> Result<String, String> {
    let (seed, start, length) = input_parser::input(input).map_err(|e| e.to_string())?;
    let seed = seed.as_bytes();
    let start = start + 100_000_000_000_000;

    let bytes: Vec<u8> = (start - 1..start - 1 + length)
        .map(|p| letter(seed, p))
        .collect();

    String::from_utf8(bytes).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"Seed: abcde
Password start: 60
Password length: 8"#;

    #[test]
    fn test_part_one() {
        assert_eq!(Ok("dceacbed".to_owned()), get_part_one(INPUT));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Ok("edebcaac".to_owned()), get_part_two(INPUT));
    }
}
