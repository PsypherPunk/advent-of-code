use num_complex::Complex;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

type Point = Complex<isize>;

const INF: usize = usize::MAX / 4;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Wall,
    Open,
}

type Rooms = Vec<Vec<char>>;
type Tiles = Vec<Vec<Tile>>;

struct Room {
    /// Recursive mode: the names of the rooms it contains.
    rooms: Rooms,
    /// Mundane mode: walls and floors.
    mundane: Tiles,
}

type Schematic = HashMap<char, Room>;

#[derive(Clone, Copy)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Side {
    const ALL: [Side; 4] = [Side::Left, Side::Right, Side::Top, Side::Bottom];

    /// The step taken when leaving a room through this side.
    fn delta(self) -> Point {
        match self {
            Self::Left => Point::new(0, -1),
            Self::Right => Point::new(0, 1),
            Self::Top => Point::new(-1, 0),
            Self::Bottom => Point::new(1, 0),
        }
    }

    fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
        }
    }

    /// The door's cell in a mundane room of `size` x `size`; also the
    /// position of the child that holds that door of a recursive room:
    /// doors are at midpoints.
    fn door(self, size: usize) -> Point {
        let (mid, last) = (size as isize / 2, size as isize - 1);
        match self {
            Self::Left => Point::new(mid, 0),
            Self::Right => Point::new(mid, last),
            Self::Top => Point::new(0, mid),
            Self::Bottom => Point::new(last, mid),
        }
    }
}

/// Everything a parent needs to know about a room, indexed by `Side as usize`.
struct Summary {
    /// Shortest path between two doors, staying inside the room.
    ports: [[usize; 4]; 4],
    /// Nearest left-boundary door (any depth) to each door.
    from_left: [usize; 4],
    /// Each door to the nearest right-boundary door.
    to_right: [usize; 4],
    /// Nearest left-boundary door to nearest right-boundary door.
    through: usize,
}

peg::parser! {
    grammar workshop() for str {
        rule _() = ['\n' | '\r' | ' ']*

        rule name() -> char = ['0'..='9' | 'a'..='z' | 'A'..='Z']

        rule rooms() -> Rooms = (name()+) ** "\n"

        rule tile() -> Tile
            = "#" { Tile::Wall }
            / "." { Tile::Open }

        rule tiles() -> Tiles = (tile()+) ** "\n"

        rule room() -> (char, Room)
            = "Room \"" n:name() "\":" _ rooms:rooms() _ mundane:tiles() {
                (n, Room { rooms, mundane })
            }

        pub rule schematic() -> Schematic
            = rooms:(room() ** _) { rooms.into_iter().collect() }
    }
}

fn get<T>(grid: &[Vec<T>], point: Point) -> Option<&T> {
    grid.get(usize::try_from(point.re).ok()?)?
        .get(usize::try_from(point.im).ok()?)
}

/// Steps from the nearest of `sources` to every reachable open tile.
fn flood(tiles: &Tiles, sources: &[Point]) -> HashMap<Point, usize> {
    let mut distances: HashMap<Point, usize> = sources.iter().map(|&p| (p, 0)).collect();
    let mut queue: VecDeque<Point> = sources.iter().copied().collect();

    while let Some(point) = queue.pop_front() {
        for side in Side::ALL {
            let next = point + side.delta();
            if get(tiles, next) == Some(&Tile::Open) && !distances.contains_key(&next) {
                distances.insert(next, distances[&point] + 1);
                queue.push_back(next);
            }
        }
    }
    distances
}

/// The summary of a room deployed in mundane mode.
fn base(tiles: &Tiles) -> Summary {
    let size = tiles.len();
    let edge = |col: isize| -> Vec<Point> {
        (0..size as isize)
            .map(|row| Point::new(row, col))
            .filter(|&p| get(tiles, p) == Some(&Tile::Open))
            .collect()
    };
    let (left, right) = (edge(0), edge(size as isize - 1));
    let distance = |from: &HashMap<Point, usize>, to: Point| from.get(&to).copied().unwrap_or(INF);

    let doors = Side::ALL.map(|side| side.door(size));
    let from_doors = doors.map(|door| flood(tiles, &[door]));
    let from_left = flood(tiles, &left);
    let from_right = flood(tiles, &right);

    Summary {
        ports: from_doors
            .each_ref()
            .map(|d| doors.map(|door| distance(d, door))),
        from_left: doors.map(|door| distance(&from_left, door)),
        to_right: doors.map(|door| distance(&from_right, door)),
        through: right
            .iter()
            .map(|&p| distance(&from_left, p))
            .min()
            .unwrap_or(INF),
    }
}

fn node(room: Point, side: Side, size: usize) -> usize {
    (room.re as usize * size + room.im as usize) * 4 + side as usize
}

fn unnode(node: usize, size: usize) -> (Point, Side) {
    let cell = node / 4;
    let room = Point::new((cell / size) as isize, (cell % size) as isize);
    (room, Side::ALL[node % 4])
}

/// Dijkstra over every door of every child room, using the childrens'
/// summaries to cross them.
fn dijkstra(
    children: &Rooms,
    lower: &HashMap<char, Summary>,
    sources: &[(usize, usize)],
) -> Vec<usize> {
    let size = children.len();
    let mut distances = vec![INF; size * size * 4];
    let mut open = BinaryHeap::new();
    for &(node, distance) in sources {
        if distance < distances[node] {
            distances[node] = distance;
            open.push(Reverse((distance, node)));
        }
    }

    while let Some(Reverse((distance, current))) = open.pop() {
        if distance > distances[current] {
            continue;
        }
        let (room, side) = unnode(current, size);
        let summary = &lower[get(children, room).unwrap()];

        let within = Side::ALL.iter().map(|&other| {
            (
                node(room, other, size),
                summary.ports[side as usize][other as usize],
            )
        });
        let neighbour = room + side.delta();
        let across = get(children, neighbour).map(|_| (node(neighbour, side.opposite(), size), 1));

        for (next, cost) in within.chain(across) {
            if distance + cost < distances[next] {
                distances[next] = distance + cost;
                open.push(Reverse((distance + cost, next)));
            }
        }
    }
    distances
}

/// The summary of a room whose children have the summaries in `lower`.
fn ascend(children: &Rooms, lower: &HashMap<char, Summary>) -> Summary {
    let size = children.len();
    let summary_at = |room: Point| &lower[get(children, room).unwrap()];
    let doors = Side::ALL.map(|side| node(side.door(size), side, size));

    let left_sources: Vec<(usize, usize)> = (0..size as isize)
        .flat_map(|row| {
            let room = Point::new(row, 0);
            Side::ALL.map(|side| {
                (
                    node(room, side, size),
                    summary_at(room).from_left[side as usize],
                )
            })
        })
        .collect();
    let right_sources: Vec<(usize, usize)> = (0..size as isize)
        .flat_map(|row| {
            let room = Point::new(row, size as isize - 1);
            Side::ALL.map(|side| {
                (
                    node(room, side, size),
                    summary_at(room).to_right[side as usize],
                )
            })
        })
        .collect();

    let from_left = dijkstra(children, lower, &left_sources);
    let from_right = dijkstra(children, lower, &right_sources);

    Summary {
        ports: doors.map(|from| {
            let distances = dijkstra(children, lower, &[(from, 0)]);
            doors.map(|to| distances[to])
        }),
        from_left: doors.map(|door| from_left[door]),
        to_right: doors.map(|door| from_right[door]),
        through: right_sources
            .iter()
            .map(|&(door, to_right)| from_left[door] + to_right)
            .min()
            .unwrap_or(INF),
    }
}

fn fewest_steps(schematic: &Schematic, root: char, expansions: usize) -> Option<usize> {
    let mut summaries: HashMap<char, Summary> = schematic
        .iter()
        .map(|(&name, room)| (name, base(&room.mundane)))
        .collect();

    // The initial map is already one level above the mundane rooms.
    for _ in 0..=expansions {
        summaries = schematic
            .iter()
            .map(|(&name, room)| (name, ascend(&room.rooms, &summaries)))
            .collect();
    }

    summaries
        .get(&root)
        .map(|summary| summary.through)
        .filter(|&steps| steps < INF)
}

pub fn get_part_one(input: &str) -> Result<usize, String> {
    let schematic = workshop::schematic(input.trim()).map_err(|e| e.to_string())?;
    fewest_steps(&schematic, 'T', 8).ok_or_else(|| "no path through the workshop".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

    #[test]
    fn test_part_one() {
        assert_eq!(Ok(19472200), get_part_one(INPUT));
    }
}
