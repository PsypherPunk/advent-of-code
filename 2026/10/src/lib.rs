use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

use num_complex::Complex;
use rustc_hash::FxHashMap;

const DEAD: u16 = u16::MAX;

type Point = Complex<isize>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

struct Layout {
    steps: [Vec<u16>; 4],
    distance: Vec<u16>,
    robots: Vec<u16>,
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

    fn layout(&self) -> Layout {
        let field = self.shelter_distances();
        let mut ids: Vec<Vec<Option<u16>>> = self
            .tiles
            .iter()
            .map(|line| vec![None; line.len()])
            .collect();
        let mut cells = Vec::new();

        for (row, line) in self.tiles.iter().enumerate() {
            for (col, &tile) in line.iter().enumerate() {
                if matches!(tile, Tile::Path | Tile::Shelter) {
                    ids[row][col] = Some(cells.len() as u16);
                    cells.push((Point::new(row as isize, col as isize), field[row][col]));
                }
            }
        }

        let id_at = |point: Point| -> Option<u16> {
            let (row, col) = index(point)?;
            *ids.get(row)?.get(col)?
        };
        let steps = DIRECTIONS.map(|direction| {
            cells
                .iter()
                .enumerate()
                .map(|(id, &(point, _))| id_at(point + direction).unwrap_or(id as u16))
                .collect::<Vec<u16>>()
        });
        let distance = cells
            .iter()
            .map(|&(_, d)| d.map_or(DEAD, |d| d as u16))
            .collect();
        let robots = self.robots.iter().filter_map(|&r| id_at(r)).collect();

        Layout {
            steps,
            distance,
            robots,
        }
    }

    /// A* over the *set* of occupied cells (robots are interchangeable).
    fn broadcast_instructions(&self) -> Option<u32> {
        let Layout {
            steps,
            distance,
            robots,
        } = self.layout();
        let n = robots.len();
        let bits = (usize::BITS - distance.len().saturating_sub(1).leading_zeros()).max(1);
        assert!(bits as usize * n <= 128, "state does not fit in a u128");
        let mask = (1u128 << bits) - 1;

        // Sorted cell indices <-> one integer key.
        let pack = |cells: &[u16]| {
            cells
                .iter()
                .fold(0u128, |key, &c| (key << bits) | u128::from(c))
        };
        // Largest nearest-shelter distance: admissible and consistent.
        let heuristic = |cells: &[u16]| {
            cells
                .iter()
                .map(|&c| distance[c as usize])
                .max()
                .unwrap_or(0)
        };

        let mut cells = robots;
        cells.sort_unstable();
        let h0 = heuristic(&cells);
        if h0 == DEAD {
            return None;
        }

        let start = pack(&cells);
        let mut best: FxHashMap<u128, u32> = FxHashMap::from_iter([(start, 0)]);
        let mut open = BinaryHeap::from([Reverse((u32::from(h0), Reverse(0u32), start))]);
        let mut next = Vec::with_capacity(n);

        while let Some(Reverse((f, Reverse(g), key))) = open.pop() {
            if best[&key] < g {
                continue; // stale entry
            }
            if f == g {
                return Some(g); // h == 0: every robot is on a shelter
            }
            for (slot, shift) in cells.iter_mut().rev().zip((0..).step_by(bits as usize)) {
                *slot = ((key >> shift) & mask) as u16;
            }

            for table in &steps {
                next.clear();
                next.extend(cells.iter().map(|&c| {
                    let target = table[c as usize];
                    if cells.contains(&target) { c } else { target }
                }));
                next.sort_unstable();

                let h = heuristic(&next);
                if h == DEAD {
                    continue; // robot can never reach a shelter
                }
                let (g, key) = (g + 1, pack(&next));
                if best.get(&key).is_none_or(|&b| g < b) {
                    best.insert(key, g);
                    open.push(Reverse((g + u32::from(h), Reverse(g), key)));
                }
            }
        }
        None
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

pub fn get_part_one(input: &str) -> Result<usize, String> {
    regions::map(input.trim())
        .map_err(|e| e.to_string())?
        .iter()
        .map(|region| {
            region
                .min_instructions()
                .ok_or_else(|| "a robot cannot reach a shelter".to_string())
        })
        .product()
}

pub fn get_part_two(input: &str) -> Result<u64, String> {
    regions::map(input.trim())
        .map_err(|e| e.to_string())?
        .iter()
        .map(|region| {
            region
                .broadcast_instructions()
                .map(u64::from)
                .ok_or_else(|| "a robot cannot reach a shelter".to_string())
        })
        .product()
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
        assert_eq!(Ok(11424), get_part_two(INPUT));
    }
}
