use std::collections::VecDeque;

use num_complex::Complex;

type Point = Complex<isize>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

const DIRECTIONS: [Point; 4] = [
    Point::new(-1, 0),
    Point::new(1, 0),
    Point::new(0, -1),
    Point::new(0, 1),
];

fn index(point: Point) -> Option<(usize, usize)> {
    Some((
        usize::try_from(point.re).ok()?,
        usize::try_from(point.im).ok()?,
    ))
}

pub struct Region {
    tiles: Vec<Vec<Tile>>,
    robots: Vec<Point>,
}

impl From<Vec<Vec<Tile>>> for Region {
    fn from(mut tiles: Vec<Vec<Tile>>) -> Self {
        let mut robots = Vec::new();
        for (row, line) in tiles.iter_mut().enumerate() {
            for (col, tile) in line.iter_mut().enumerate() {
                if *tile == Tile::Robot {
                    robots.push(Point::new(row as isize, col as isize));
                    *tile = Tile::Path;
                }
            }
        }
        Self { tiles, robots }
    }
}

impl Region {
    fn tile(&self, point: Point) -> Option<Tile> {
        let (row, col) = index(point)?;
        self.tiles.get(row)?.get(col).copied()
    }

    /// Multi-source BFS: steps from each walkable tile to its nearest shelter.
    fn shelter_distances(&self) -> Vec<Vec<Option<usize>>> {
        let mut distances: Vec<Vec<Option<usize>>> = self
            .tiles
            .iter()
            .map(|line| vec![None; line.len()])
            .collect();
        let mut queue = VecDeque::new();

        for (row, line) in self.tiles.iter().enumerate() {
            for (col, &tile) in line.iter().enumerate() {
                if tile == Tile::Shelter {
                    distances[row][col] = Some(0);
                    queue.push_back((Point::new(row as isize, col as isize), 0));
                }
            }
        }

        while let Some((point, distance)) = queue.pop_front() {
            for direction in DIRECTIONS {
                let next = point + direction;
                if self.tile(next) != Some(Tile::Path) {
                    continue;
                }
                let (row, col) = index(next).expect("tile succeeded");
                if distances[row][col].is_none() {
                    distances[row][col] = Some(distance + 1);
                    queue.push_back((next, distance + 1));
                }
            }
        }
        distances
    }

    /// Sum of each robot's distance to its nearest shelter; `None` if any robot is cut off.
    fn min_instructions(&self) -> Option<usize> {
        let distances = self.shelter_distances();
        self.robots
            .iter()
            .map(|&robot| {
                let (row, col) = index(robot)?;
                distances[row][col]
            })
            .sum()
    }
}

peg::parser! {
    grammar regions() for str {
        rule tile() -> Tile
            = "." { Tile::Path }
            / "#" { Tile::Crystal }
            / "@" { Tile::Robot }
            / "S" { Tile::Shelter }

        rule row() -> Vec<Tile> = tile()+

        rule region() -> Region
            = rows:(row() ** "\n") { Region::from(rows) }

        pub rule map() -> Vec<Region> = region() ** "\n\n"
    }
}

fn parse(input: &str) -> Result<Vec<Region>, String> {
    regions::map(input.trim()).map_err(|e| e.to_string())
}

pub fn get_part_one(input: &str) -> Result<usize, String> {
    parse(input)?
        .iter()
        .map(|region| {
            region
                .min_instructions()
                .ok_or_else(|| "a robot cannot reach a shelter".to_string())
        })
        .product()
}

pub fn get_part_two(_input: &str) -> Result<usize, String> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"#;

    #[test]
    fn test_part_one() {
        assert_eq!(Ok(48384), get_part_one(INPUT));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Ok(2), get_part_two(INPUT));
    }
}
