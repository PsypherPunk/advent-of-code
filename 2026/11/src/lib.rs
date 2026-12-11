use std::cmp::Ordering;

struct Instruction {
    sign: isize,
    offset: isize,
    condition: Option<(Ordering, isize)>,
}

impl Instruction {
    fn holds(&self, acc: isize) -> bool {
        self.condition
            .is_none_or(|(ordering, bound)| acc.cmp(&bound) == ordering)
    }

    fn apply(&self, acc: isize) -> isize {
        if self.holds(acc) {
            self.sign * acc + self.offset
        } else {
            acc
        }
    }
}

peg::parser! {
    grammar program() for str {
        rule integer() -> isize
            = n:$("-"? ['0'..='9']+) {? n.parse().or(Err("invalid integer")) }

        rule operation() -> (isize, isize)
            = "acc + " x:integer() { (1, x) }
            / x:integer() " - acc" { (-1, x) }

        rule ordering() -> Ordering
            = "<" { Ordering::Less }
            / ">" { Ordering::Greater }

        rule condition() -> (Ordering, isize)
            = " if acc " o:ordering() " " y:integer() { (o, y) }

        rule instruction() -> Instruction
            = "acc = " op:operation() condition:condition()? {
                Instruction { sign: op.0, offset: op.1, condition }
            }

        pub rule instructions() -> Vec<Instruction> = instruction() ** "\n"
    }
}

pub fn get_part_one(input: &str) -> Result<isize, String> {
    Ok(program::instructions(input.trim())
        .map_err(|e| e.to_string())?
        .iter()
        .fold(2026, |acc, i| i.apply(acc)))
}

pub fn get_part_two(_input: &str) -> Result<usize, String> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359"#;

    #[test]
    fn test_part_one() {
        assert_eq!(Ok(3545), get_part_one(INPUT));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Ok(2), get_part_two(INPUT));
    }
}
