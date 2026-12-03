use std::cmp::min;

pub fn get_part_one(input: &str) -> usize {
    let map = input
        .trim_end()
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    map.iter()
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
        .sum()
}

pub fn get_part_two(input: &str) -> usize {
    let map = input
        .trim_end()
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let filled_rows = map
        .iter()
        .enumerate()
        .filter_map(|(y, row)| {
            let columns = row
                .iter()
                .enumerate()
                .filter_map(|(x, &position)| (position == '#').then_some(x))
                .collect::<Vec<_>>();

            (!columns.is_empty()).then_some((y, columns))
        })
        .collect::<Vec<_>>();

    filled_rows
        .iter()
        .enumerate()
        .map(|(row_index, (y0, columns))| {
            let y0 = *y0;

            columns
                .iter()
                .map(|&x0| {
                    filled_rows
                        .iter()
                        .skip(row_index + 1)
                        .flat_map(|(y1, columns)| {
                            let start = columns.partition_point(|&x1| x1 < x0);

                            columns[start..]
                                .iter()
                                .copied()
                                .take_while(|&x1| x1 < map.len())
                                .map(|x1| (*y1, x1))
                        })
                        .filter(|&(y1, x1)| {
                            x0 + x1 + y1 >= y0
                                && y0 + y1 + x0 >= x1
                                && x0 + x1 + y0 >= y1
                                && y0 + y1 + x1 >= x0
                                && x0 + x1 + y1 - y0 < 2 * map.len()
                                && y0 + y1 + x0 - x1 < 2 * map.len()
                                && x0 + x1 + y0 - y1 < 2 * map.len()
                                && y0 + y1 + x1 - x0 < 2 * map.len()
                                && (y0 + y1 + x0 - x1) % 2 == 0
                                && (x0 + x1 + y1 - y0) % 2 == 0
                                && (y0 + y1 + x1 - x0) % 2 == 0
                                && (x0 + x1 + y0 - y1) % 2 == 0
                                && map[(y0 + y1 + x0 - x1) / 2][(x0 + x1 + y1 - y0) / 2] == '#'
                                && map[(y0 + y1 + x1 - x0) / 2][(x0 + x1 + y0 - y1) / 2] == '#'
                        })
                        .count()
                })
                .sum::<usize>()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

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
        assert_eq!(expected, get_part_one(input));
    }

    #[parameterized(input = {
        r#"#...#
.....
.....
.....
#...#"#,
        r#".#...
....#
.....
#....
...#."#,
        r#"..#..
.....
#...#
.....
..#.."#,
        r#"....#..
.......
#......
.......
......#
.......
..#...."#,
        r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#,
        r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#,
        r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
        r#"#######
#######
#######
#######
#######
#######
#######"#,
    }, expected = {
        1,
        1,
        1,
        1,
        6,
        6,
        5,
        196,
    })]
    fn test_part_two(input: &str, expected: usize) {
        assert_eq!(expected, get_part_two(input));
    }
}
