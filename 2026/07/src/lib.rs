use num_complex::Complex;
use std::collections::{BTreeMap, HashMap};
use std::iter::once;

const EPSILON: f64 = 1e-9;
const CONSTANT: &str = ""; // key holding the constant term of an equation

/// Linear equation over complex coordinates:
/// `sum(coefficient * location) = constant`, keyed by location name.
type Equation = BTreeMap<String, Complex<f64>>;

fn equation(constant: Complex<f64>, terms: &[(&str, f64)]) -> Equation {
    once((CONSTANT.to_string(), constant))
        .chain(
            terms.iter().map(|&(location, coefficient)| {
                (location.to_string(), Complex::new(coefficient, 0.0))
            }),
        )
        .collect()
}

peg::parser! {
    grammar instructions() for str {
        rule _() = [' ' | '\n']*

        rule location() -> &'input str = $(['A'..='Z']+)

        rule number() -> f64 = n:$(['+' | '-']? ['0'..='9']+) {? n.parse().or(Err("number")) }

        rule coordinates() -> Complex<f64> = x:number() "," y:number() { Complex::new(x, y) }

        rule absolute() -> Equation
            = target:location() " is at " position:coordinates()
                { equation(position, &[(target, 1.0)]) }

        rule relative() -> Equation
            = target:location() " is " offset:coordinates() " from " origin:location()
                { equation(offset, &[(target, 1.0), (origin, -1.0)]) }

        rule midpoint() -> Equation
            = target:location() " is between " a:location() " and " b:location()
                { equation(Complex::new(0.0, 0.0), &[(target, 2.0), (a, -1.0), (b, -1.0)]) }

        pub rule equations() -> Vec<Equation>
            = equations:((absolute() / relative() / midpoint()) ** _) _ { equations }
    }
}

fn get_pivot_rows(equations: &mut [Equation]) -> HashMap<String, usize> {
    (0..equations.len())
        .filter_map(|row| {
            let (pivot, pivot_coefficient) = equations[row]
                .iter()
                .find(|(location, coefficient)| {
                    *location != CONSTANT && coefficient.norm() > EPSILON
                })
                .map(|(location, coefficient)| (location.clone(), *coefficient))?;

            equations[row]
                .values_mut()
                .for_each(|coefficient| *coefficient /= pivot_coefficient);

            let pivot_equation = equations[row].clone();
            equations
                .iter_mut()
                .enumerate()
                .filter(|(other_row, _)| *other_row != row)
                .for_each(|(_, other)| {
                    let factor = other.get(&pivot).copied().unwrap_or_default();
                    if factor.norm() > EPSILON {
                        pivot_equation.iter().for_each(|(location, coefficient)| {
                            *other.entry(location.clone()).or_default() -= factor * coefficient;
                        });
                    }
                });

            Some((pivot, row))
        })
        .collect()
}

/// [Gauss-Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination)
pub fn get_part_one(input: &str) -> Result<String, String> {
    let mut equations = instructions::equations(input).map_err(|e| e.to_string())?;
    let pivot_rows = get_pivot_rows(&mut equations);

    let shovel = pivot_rows
        .get("SHOVEL")
        .map(|&row| equations[row][CONSTANT])
        .ok_or("could not find SHOVEL")?;

    Ok(format!("{},{}", shovel.re.round(), shovel.im.round(),))
}

pub fn get_part_two(input: &str) -> Result<String, String> {
    let mut equations = instructions::equations(input).map_err(|e| e.to_string())?;
    let pivot_rows = get_pivot_rows(&mut equations);

    let x = pivot_rows
        .get("X")
        .map(|&row| equations[row][CONSTANT])
        .ok_or("could not find X")?;

    Ok(format!("{},{}", x.re.round(), x.im.round()))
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
