fn get_colors(input: &str) -> Vec<usize> {
    input
        .trim_end()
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
        .collect::<Vec<_>>()
}

/// The distance between colours on the six-colour cycle.
fn get_distance(from: usize, to: usize) -> usize {
    (to + 5 - from) % 6 + 1
}

/// Sums the distance to the next matching waypoint for each instruction.
pub fn get_part_one(input: &str) -> Result<usize, String> {
    let (_, distance) = get_colors(input)
        .iter()
        .fold((0, 0), |(at, distance), &target| {
            (target, distance + get_distance(at, target))
        });

    Ok(distance)
}

/// Starts from a 6-step-per-instruction baseline and subtracts the
/// greedy route's distance shortfall. The shortfall is determined by
/// the lowest-index available non-red/-starting colour.
pub fn get_part_two(input: &str) -> Result<usize, String> {
    let (count, adjustment) = get_colors(input)
        .iter()
        .fold([0; 6], |mut waypoints, &color| {
            waypoints[color] += 1;
            waypoints
        })
        .iter()
        .enumerate()
        .fold((0, 0), |(count, adjustment), (color, &frequency)| {
            (
                count + frequency,
                if adjustment == 0 && color > 0 && frequency > 0 {
                    6 - color
                } else {
                    adjustment
                },
            )
        });

    Ok(6 * count - adjustment)
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(input = {
        "obbvb",
        "roygbv",
        "vbgyor",
        "vvvvvv",
    }, expected = {
        16,
        11,
        30,
        35
    })]
    fn test_part_one(input: &str, expected: usize) {
        assert_eq!(Ok(expected), get_part_one(input));
    }

    #[parameterized(input = {
        "rybryb",
        "vrvbvg",
        "groovyyoyo",
        "roygbvroygbvroygbv",
    }, expected = {
        32,
        33,
        55,
        103
    })]
    fn test_part_two(input: &str, expected: usize) {
        assert_eq!(Ok(expected), get_part_two(input));
    }
}
