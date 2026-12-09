use num_complex::Complex;
use std::collections::HashMap;

type Point = Complex<isize>;
type Graph = HashMap<Point, Tile>;

const UP: Point = Point::new(-1, 0);
const DOWN: Point = Point::new(1, 0);
const LEFT: Point = Point::new(0, -1);
const RIGHT: Point = Point::new(0, 1);
const ALL_DIRECTIONS: [Point; 4] = [UP, DOWN, LEFT, RIGHT];

struct Shape {
    glyph: u8,
    exits: [Point; 2],
    cost: isize,
}

const SHAPES: [Shape; 6] = [
    Shape {
        glyph: b'|',
        exits: [UP, DOWN],
        cost: 2,
    },
    Shape {
        glyph: b'-',
        exits: [LEFT, RIGHT],
        cost: 3,
    },
    Shape {
        glyph: b'F',
        exits: [DOWN, RIGHT],
        cost: 5,
    },
    Shape {
        glyph: b'7',
        exits: [DOWN, LEFT],
        cost: 7,
    },
    Shape {
        glyph: b'L',
        exits: [UP, RIGHT],
        cost: 11,
    },
    Shape {
        glyph: b'J',
        exits: [UP, LEFT],
        cost: 13,
    },
];

/// A tile's candidate links to other points.
enum Tile {
    /// Exactly two links: the shape is known.
    Resolved([Point; 2]),
    /// More than two links: still to be narrowed down.
    Open(Vec<Point>),
    /// Fewer than two links: cannot be part of a loop.
    DeadEnd(Vec<Point>),
}

impl Tile {
    fn from_links(links: Vec<Point>) -> Self {
        match links.len() {
            2 => Self::Resolved([links[0], links[1]]),
            n if n > 2 => Self::Open(links),
            _ => Self::DeadEnd(links),
        }
    }

    fn links(&self) -> &[Point] {
        match self {
            Self::Resolved(links) => links,
            Self::Open(links) | Self::DeadEnd(links) => links,
        }
    }
}

fn shape_of(glyph: u8) -> Option<&'static Shape> {
    SHAPES.iter().find(|shape| shape.glyph == glyph)
}

fn infer_shape(point: Point, links: &[Point; 2]) -> Option<&'static Shape> {
    SHAPES.iter().find(|shape| {
        shape
            .exits
            .iter()
            .all(|&exit| links.contains(&(point + exit)))
    })
}

peg::parser! {
    grammar tiles() for str {
        rule _() = [' ' | '\n']*

        /// Relative links for a tile, or `None` if it is skipped (e.g. '#').
        rule tile() -> Option<Vec<Point>>
            = c:['|' | '-' | 'F' | '7' | 'L' | 'J'] { shape_of(c as u8).map(|s| s.exits.to_vec()) }
            / "." { Some(ALL_DIRECTIONS.to_vec()) }
            / [^ '\n'] { None }

        rule row() -> Vec<Option<Vec<Point>>> = tile()+

        pub rule layout() -> Vec<Vec<Option<Vec<Point>>>> = row() ** _
    }
}

fn parse(input: &str) -> Result<Graph, String> {
    let rows = tiles::layout(input.trim()).map_err(|e| e.to_string())?;
    Ok(rows
        .into_iter()
        .enumerate()
        .flat_map(|(row, tiles)| {
            tiles
                .into_iter()
                .enumerate()
                .filter_map(move |(col, tile)| {
                    let point = Point::new(row as isize, col as isize);
                    let links = tile?.into_iter().map(|d| d + point).collect();
                    Some((point, Tile::from_links(links)))
                })
        })
        .collect())
}

fn is_resolved(graph: &Graph, point: Point) -> bool {
    matches!(graph.get(&point), Some(Tile::Resolved(_)))
}

/// Both points list each other as links.
fn is_mutual(graph: &Graph, a: Point, b: Point) -> bool {
    graph.get(&b).is_some_and(|tile| tile.links().contains(&a))
}

/// Walks resolved tiles from `from` via `via`; returns where the chain stops and its length.
fn follow_chain(from: Point, via: Point, graph: &Graph) -> Option<(Point, usize)> {
    let (mut previous, mut current, mut length) = (from, via, 2);
    while current != from && is_resolved(graph, current) {
        let next = graph[&current].links().iter().find(|&&q| q != previous)?;
        (previous, current, length) = (current, *next, length + 1);
    }
    Some((current, length))
}

fn prune_links(point: Point, graph: &Graph, check_chains: bool) -> Option<Vec<Point>> {
    let mut valid: Vec<Point> = graph[&point]
        .links()
        .iter()
        .copied()
        .filter(|&link| is_mutual(graph, point, link))
        .collect();
    let resolved: Vec<Point> = valid
        .iter()
        .copied()
        .filter(|&link| is_resolved(graph, link))
        .collect();

    if resolved.len() == 2 {
        return Some(resolved);
    }

    if check_chains && resolved.len() == 1 {
        let (chain_end, chain_length) = follow_chain(point, resolved[0], graph)?;
        if chain_length < graph.len() {
            valid.retain(|&link| link != chain_end);
        }
    }
    Some(valid)
}

fn resolve(graph: &mut Graph, check_chains: bool) {
    let mut open: Vec<Point> = graph.keys().copied().collect();
    let mut changed = true;

    while changed {
        changed = false;
        open.retain(|point| matches!(graph[point], Tile::Open(_)));
        for &point in &open {
            if let Some(valid) = prune_links(point, graph, check_chains)
                && valid != graph[&point].links()
            {
                graph.insert(point, Tile::from_links(valid));
                changed = true;
            }
        }
    }
}

fn key(point: Point) -> isize {
    point.re + 1 + point.im * 1000
}

fn checksum(graph: &Graph) -> isize {
    graph
        .iter()
        .filter_map(|(&point, tile)| match tile {
            Tile::Resolved(links) => Some(key(point) * infer_shape(point, links)?.cost),
            _ => None,
        })
        .sum()
}

pub fn get_part_one(input: &str) -> Result<isize, String> {
    let mut graph = parse(input)?;
    resolve(&mut graph, false);

    Ok(checksum(&graph))
}

pub fn get_part_two(input: &str) -> Result<isize, String> {
    let mut graph = parse(input)?;
    resolve(&mut graph, true);

    Ok(checksum(&graph))
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(input = {
        r#"...#..
......
F...F.
L..7..
......
...#.."#,
        r#"F-7
|#|
L-J"#,
        r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."#,
    }, expected = {
        290521,
        50104,
        1853455,
    })]
    fn test_part_one(input: &str, expected: isize) {
        assert_eq!(Ok(expected), get_part_one(input));
    }

    #[parameterized(input = {
        r#"F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ"#,
        r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."#,
    }, expected = {
        662985,
        2663193,
    })]
    fn test_part_two(input: &str, expected: isize) {
        assert_eq!(Ok(expected), get_part_two(input));
    }
}
