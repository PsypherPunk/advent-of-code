use std::cmp::min;

pub fn get_part_one(input: &str) -> Result<usize, String> {
    let map = input
        .trim_end()
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let squares = map
        .iter()
        .enumerate()
        .map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &position)| position == '#')
                .flat_map(|(x, _)| {
                    (1..min(row.len() - x, map.len() - y)).map(move |side| (x, side))
                })
                .filter(|&(x, side)| {
                    map[y + side][x + side] == '#'
                        && map[y][x + side] == '#'
                        && map[y + side][x] == '#'
                })
                .count()
        })
        .sum();

    Ok(squares)
}

pub fn get_part_two(_input: &str) -> Result<usize, String> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    const INPUT: &str = r#""#;

    #[parameterized(input = {
        r#"#...#
.....
.....
.....
#...#"#,
        r#".#..#
.....
.....
.#..#
....."#,
        r#".....
.....
.##..
.##..
....."#,
        r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
        r#"#..#
.##.
.##.
#..#"#,
        r#"#...#
.....
..#.#
.....
#.#.#"#,
        r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#,
        r#".##..
.##.#
.....
#.##.
..##."#,
        r#"#.#.#
.....
#.#.#
.....
#.#.#"#,
        r#"#####
#####
#####
#####
#####"#,
    }, expected = {
        1,
        1,
        1,
        1,
        2,
        2,
        2,
        2,
        5,
        30,
    })]
    fn test_part_one(input: &str, expected: usize) {
        assert_eq!(Ok(expected), get_part_one(input));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Ok(2), get_part_two(INPUT));
    }
}
