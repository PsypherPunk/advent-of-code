use num_complex::Complex;
use std::collections::{BTreeMap, HashMap};

const EPSILON: f64 = 1e-9;

fn is_significant(value: &Complex<f64>) -> bool {
    value.norm() > EPSILON
}

/// Linear equation over complex coordinates:
/// `sum(coefficient * location) = constant`.
/// Location names borrow from the input, so keys are `Copy`.
#[derive(Clone)]
struct Equation<'a> {
    terms: BTreeMap<&'a str, Complex<f64>>,
    constant: Complex<f64>,
}

impl<'a> Equation<'a> {
    fn new(constant: Complex<f64>, terms: &[(&'a str, f64)]) -> Self {
        // Accumulate, so a location repeated in one equation sums correctly.
        let terms = terms
            .iter()
            .fold(BTreeMap::new(), |mut map, &(location, coefficient)| {
                *map.entry(location).or_default() += Complex::new(coefficient, 0.0);
                map
            });
        Self { terms, constant }
    }

    fn divide_by(&mut self, divisor: Complex<f64>) {
        self.constant /= divisor;
        self.terms
            .values_mut()
            .for_each(|coefficient| *coefficient /= divisor);
    }

    fn subtract_scaled(&mut self, other: &Equation<'a>, factor: Complex<f64>) {
        self.constant -= factor * other.constant;
        other.terms.iter().for_each(|(&location, &coefficient)| {
            *self.terms.entry(location).or_default() -= factor * coefficient;
        });
    }

    /// The location this equation pins down, if it involves exactly one.
    fn solved(&self) -> Option<(&'a str, Complex<f64>)> {
        let mut live = self.terms.iter().filter(|(_, c)| is_significant(c));
        match (live.next(), live.next()) {
            (Some((&location, _)), None) => Some((location, self.constant)),
            _ => None,
        }
    }
}

peg::parser! {
    grammar instructions() for str {
        rule _() = [' ' | '\r' | '\n']*

        rule location() -> &'input str = $(['A'..='Z']+)

        rule number() -> f64 = n:$(['+' | '-']? ['0'..='9']+) {? n.parse().or(Err("number")) }

        rule coordinates() -> Complex<f64> = x:number() "," y:number() { Complex::new(x, y) }

        rule absolute() -> Equation<'input>
            = target:location() " is at " position:coordinates()
                { Equation::new(position, &[(target, 1.0)]) }

        rule relative() -> Equation<'input>
            = target:location() " is " offset:coordinates() " from " origin:location()
                { Equation::new(offset, &[(target, 1.0), (origin, -1.0)]) }

        rule midpoint() -> Equation<'input>
            = target:location() " is between " a:location() " and " b:location()
                { Equation::new(Complex::new(0.0, 0.0), &[(target, 2.0), (a, -1.0), (b, -1.0)]) }

        pub rule equations() -> Vec<Equation<'input>>
            = equations:((absolute() / relative() / midpoint()) ** _) _ { equations }
    }
}

/// The parsed location instructions, as a system of linear equations.
struct Instructions<'a> {
    equations: Vec<Equation<'a>>,
}

impl<'a> Instructions<'a> {
    fn parse(input: &'a str) -> Result<Self, String> {
        instructions::equations(input)
            .map(|equations| Self { equations })
            .map_err(|e| e.to_string())
    }

    /// Gauss-Jordan elimination, keeping every location whose coordinates
    /// are fully determined by the instructions.
    /// <https://en.wikipedia.org/wiki/Gaussian_elimination>
    fn solve(self) -> Solution<'a> {
        let mut equations = self.equations;

        // Stateful pass: each equation is normalised on its pivot, which is
        // then eliminated from all the others.
        for row in 0..equations.len() {
            let Some((pivot, coefficient)) = equations[row]
                .terms
                .iter()
                .find(|(_, c)| is_significant(c))
                .map(|(&location, &c)| (location, c))
            else {
                continue;
            };

            equations[row].divide_by(coefficient);

            let pivot_equation = equations[row].clone();
            equations
                .iter_mut()
                .enumerate()
                .filter(|(other_row, _)| *other_row != row)
                .for_each(|(_, other)| {
                    if let Some(&factor) = other.terms.get(pivot).filter(|f| is_significant(f)) {
                        other.subtract_scaled(&pivot_equation, factor);
                    }
                });
        }

        Solution {
            positions: equations.iter().filter_map(Equation::solved).collect(),
        }
    }
}

struct Solution<'a> {
    positions: HashMap<&'a str, Complex<f64>>,
}

impl Solution<'_> {
    fn locate(&self, name: &str) -> Result<Complex<f64>, String> {
        self.positions
            .get(name)
            .copied()
            .ok_or_else(|| format!("could not determine {name}"))
    }
}

fn format_position(position: Complex<f64>) -> String {
    format!(
        "{},{}",
        position.re.round() as i64,
        position.im.round() as i64
    )
}

pub fn get_part_one(input: &str) -> Result<String, String> {
    Instructions::parse(input)?
        .solve()
        .locate("SHOVEL")
        .map(format_position)
}

pub fn get_part_two(input: &str) -> Result<String, String> {
    Instructions::parse(input)?
        .solve()
        .locate("X")
        .map(format_position)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;

    #[test]
    fn test_part_one() {
        assert_eq!(Ok("10185,13797".to_owned()), get_part_one(INPUT));
    }
}
