use std::collections::HashSet;
use std::iter::successors;

#[derive(Debug)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

fn octal(n: usize) -> usize {
    successors(Some(n), |&n| (n / 8 != 0).then_some(n / 8))
        .fold((0, 1), |(acc, place), n| {
            (acc + (n % 8) * place, place * 10)
        })
        .0
}

impl Button {
    fn press(&self, input: usize) -> usize {
        match self {
            Self::Append(x) => input * 10 + *x,
            Self::Multiply(x) => input * *x,
            Self::Divide(x) => input / *x,
            Self::Replace(0, b) if input == 0 => *b,
            Self::Replace(a, b) => {
                let mut acc = 0;
                let mut shift = 1;
                let mut n = input;
                while n != 0 {
                    let rem = n % 10;
                    acc += shift * if rem == *a { *b } else { rem };
                    shift *= 10;
                    n /= 10;
                }
                acc
            }
            Self::Octal => octal(input),
            Self::Backspace => input / 10,
        }
    }
}

peg::parser! {
    pub grammar buttons() for str {
        rule _() = [' ' | '\n']*

        rule integer() -> usize
            = n:$(['0'..='9']+)
                {? n.parse().or(Err("invalid integer")) }

        rule button() -> Button
            = "[" _ "*" n:integer() _ "]" { Button::Multiply(n) }
            / "[" _ "/" n:integer() _ "]" { Button::Divide(n) }
            / "[" _ "oct" _ "]" { Button::Octal }
            / "[" _ "bksp" _ "]" { Button::Backspace }
            / "[" _ from:integer() "->" to:integer() _ "]" { Button::Replace(from, to) }
            / "[" _ n:integer() _ "]" { Button::Append(n) }

        pub rule buttons() -> Vec<Button>
            = _ b:(button() ** _) _ { b }
    }
}

/// Starting with `0`, applies each button in `buttons` in every
/// possible order for `presses` presses.
///
/// Gather all the unique numbers reachable in this way by returning
/// them in a `HashSet`.
fn get_numbers_from_presses(presses: usize, buttons: &[Button]) -> HashSet<usize> {
    successors(Some(vec![0]), |numbers| {
        Some(
            numbers
                .iter()
                .flat_map(|number| buttons.iter().map(move |button| button.press(*number)))
                .collect(),
        )
    })
    .take(presses + 1)
    .flatten()
    .collect()
}

pub fn get_part_one(input: &str) -> Result<usize, String> {
    let buttons: Vec<Button> = buttons::buttons(input).map_err(|e| e.to_string())?;

    let numbers = get_numbers_from_presses(3, &buttons);

    Ok(numbers.iter().sum())
}

pub fn get_part_two(_input: &str) -> Result<usize, String> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

    #[test]
    fn test_octal() {
        assert_eq!(173, octal(123));
        assert_eq!(255, octal(173));
    }

    #[test]
    fn test_part_one() {
        assert_eq!(Ok(4268), get_part_one(INPUT));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Ok(2), get_part_two(INPUT));
    }
}
