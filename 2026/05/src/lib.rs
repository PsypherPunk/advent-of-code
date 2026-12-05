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

fn octal(mut n: usize) -> Option<usize> {
    let mut acc = 0usize;
    let mut place = 1;

    while n != 0 {
        acc = acc.checked_add((n % 8).checked_mul(place)?)?;
        n /= 8;
        if n != 0 {
            place = place.checked_mul(10)?;
        }
    }

    Some(acc)
}

fn replace_digits(mut n: usize, from: usize, to: usize) -> Option<usize> {
    if n == 0 {
        return Some(if from == 0 { to } else { 0 });
    }

    let mut acc = 0usize;
    let mut place = 1usize;
    while n != 0 {
        let digit = n % 10;
        acc = acc.checked_add(place.checked_mul(if digit == from { to } else { digit })?)?;
        n /= 10;
        if n != 0 {
            place = place.checked_mul(10)?;
        }
    }

    Some(acc)
}

impl Button {
    fn press(&self, input: usize) -> usize {
        let result = match self {
            Self::Append(x) => input.checked_mul(10).and_then(|n| n.checked_add(*x)),
            Self::Multiply(x) => input.checked_mul(*x),
            Self::Divide(x) => Some(input / *x),
            Self::Replace(from, to) => replace_digits(input, *from, *to),
            Self::Octal => octal(input),
            Self::Backspace => Some(input / 10),
        };

        result.unwrap_or(input)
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

/// Expands reachable values until no new ones are seen.
///
/// The display limit bounds the state space, ensuring this reaches a fixed point.
fn get_all_numbers(buttons: &[Button], limit: usize) -> HashSet<usize> {
    let initial = HashSet::from([0]);

    let (reached, _) = successors(Some((initial.clone(), initial)), |(reached, frontier)| {
        let next_frontier: HashSet<_> = frontier
            .iter()
            .flat_map(|number| buttons.iter().map(move |button| button.press(*number)))
            .filter(|number| *number <= limit && !reached.contains(number))
            .collect();

        (!next_frontier.is_empty()).then(|| {
            let reached = reached.union(&next_frontier).copied().collect();
            (reached, next_frontier)
        })
    })
    .last()
    .expect("the initial state is always present");

    reached
}

pub fn get_part_two(input: &str) -> Result<usize, String> {
    let buttons: Vec<Button> = buttons::buttons(input).map_err(|e| e.to_string())?;

    let numbers = get_all_numbers(&buttons, 9999);

    Ok(numbers.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

    #[test]
    fn test_octal() {
        assert_eq!(Some(173), octal(123));
        assert_eq!(Some(255), octal(173));
    }

    #[test]
    fn test_part_one() {
        assert_eq!(Ok(4268), get_part_one(INPUT));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Ok(35332647), get_part_two(INPUT));
    }
}
