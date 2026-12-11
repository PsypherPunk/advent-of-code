use std::cmp::Ordering;

type Interval = (isize, isize);

fn intersect((a, b): Interval, (c, d): Interval) -> Option<Interval> {
    let (lo, hi) = (a.max(c), b.min(d));
    (lo <= hi).then_some((lo, hi))
}

fn merge(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.sort_unstable();
    let mut merged: Vec<Interval> = Vec::with_capacity(intervals.len());
    for (lo, hi) in intervals {
        match merged.last_mut() {
            Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    merged
}

enum Operation {
    Add(isize),
    SubtractFrom(isize),
}

impl Operation {
    fn apply(&self, acc: isize) -> isize {
        match *self {
            Self::Add(x) => acc + x,
            Self::SubtractFrom(x) => x - acc,
        }
    }

    fn undo(&self, (a, b): Interval) -> Interval {
        match *self {
            Self::Add(x) => (a - x, b - x),
            Self::SubtractFrom(x) => (x - b, x - a),
        }
    }
}

struct Instruction {
    operation: Operation,
    condition: Option<(Ordering, isize)>,
}

impl Instruction {
    fn holds(&self, acc: isize) -> bool {
        self.condition
            .is_none_or(|(ordering, bound)| acc.cmp(&bound) == ordering)
    }

    fn apply(&self, acc: isize) -> isize {
        if self.holds(acc) {
            self.operation.apply(acc)
        } else {
            acc
        }
    }

    fn regions(&self) -> (Interval, Option<Interval>) {
        match self.condition {
            None => ((isize::MIN, isize::MAX), None),
            Some((Ordering::Less, y)) => ((isize::MIN, y - 1), Some((y, isize::MAX))),
            Some((_, y)) => ((y + 1, isize::MAX), Some((isize::MIN, y))),
        }
    }

    fn preimages(&self, interval: Interval) -> impl Iterator<Item = Interval> {
        let (applies, skips) = self.regions();
        let undone = intersect(self.operation.undo(interval), applies);
        let skipped = skips.and_then(|region| intersect(interval, region));
        undone.into_iter().chain(skipped)
    }
}

peg::parser! {
    grammar program() for str {
        rule integer() -> isize
            = n:$("-"? ['0'..='9']+) {? n.parse().or(Err("invalid integer")) }

        rule operation() -> Operation
            = "acc + " x:integer() { Operation::Add(x) }
            / x:integer() " - acc" { Operation::SubtractFrom(x) }


        rule ordering() -> Ordering
            = "<" { Ordering::Less }
            / ">" { Ordering::Greater }

        rule condition() -> (Ordering, isize)
            = " if acc " o:ordering() " " y:integer() { (o, y) }

        rule instruction() -> Instruction
            = "acc = " operation:operation() condition:condition()? {
                Instruction { operation, condition }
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

pub fn get_part_two(input: &str) -> Result<isize, String> {
    let intervals = program::instructions(input.trim())
        .map_err(|e| e.to_string())?
        .iter()
        .rev()
        .fold(vec![(2026, 2026)], |intervals, instruction| {
            merge(
                intervals
                    .into_iter()
                    .flat_map(|interval| instruction.preimages(interval))
                    .collect(),
            )
        });
    Ok(intervals.iter().map(|(lo, hi)| hi - lo + 1).sum())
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
        assert_eq!(Ok(40), get_part_two(INPUT));
    }
}
