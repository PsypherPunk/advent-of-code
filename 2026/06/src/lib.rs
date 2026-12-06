use std::collections::HashMap;
use std::iter::successors;

peg::parser! {
    grammar manual() for str {
        rule _() = [' ' | '\n']*

        rule integer() -> usize
            = n:$(['0'..='9']+)
                {? n.parse().or(Err("invalid integer")) }

        rule connections() -> (usize, Vec<usize>)
            = light:integer() "-" connection:(integer() ++ ",") { (light, connection) }

        pub rule instructions() -> Vec<(usize, Vec<usize>)>
            = ls:(connections() ++ "\n") [' ' | '\n']* { ls }
    }
}

fn build_grid(adjacency: &HashMap<usize, Vec<usize>>) -> Result<Vec<Vec<usize>>, &'static str> {
    let degree = |light: &usize| adjacency.get(light).map_or(0, Vec::len);
    let side_length = adjacency.len().isqrt();

    let corner = adjacency
        .keys()
        .find(|light| degree(light) == 2)
        .ok_or("no corner light found")?;

    // Top edge: follow border lights (degree <= 3) without doubling back.
    let top_row = successors(Some((None, *corner)), |&(previous, current)| {
        adjacency
            .get(&current)?
            .iter()
            .find(|&&candidate| Some(candidate) != previous && degree(&candidate) <= 3)
            .map(|&next| (Some(current), next))
    })
    .map(|(_, light)| light)
    .take(side_length)
    .collect::<Vec<_>>();

    // Each next row: the one neighbour of the light above that isn't already placed.
    let rows = successors(Some((Vec::new(), top_row)), |(row_two_above, row_above)| {
        let next_row = row_above
            .iter()
            .enumerate()
            .map(|(column, light)| {
                let placed = [
                    row_two_above.get(column),
                    column.checked_sub(1).and_then(|left| row_above.get(left)),
                    row_above.get(column + 1),
                ];
                adjacency
                    .get(light)?
                    .iter()
                    .copied()
                    .find(|neighbour| !placed.contains(&Some(neighbour)))
            })
            .collect::<Option<Vec<_>>>()?;

        Some((row_above.to_vec(), next_row))
    })
    .map(|(_, row)| row)
    .take(side_length)
    .collect::<Vec<_>>();

    (rows.len() == side_length)
        .then_some(rows)
        .ok_or("could not build grid")
}

pub fn get_part_one(input: &str) -> Result<usize, String> {
    let adjacency = manual::instructions(input)
        .map_err(|e| e.to_string())?
        .into_iter()
        .flat_map(|(light, connections)| {
            connections
                .into_iter()
                .flat_map(move |connection| [(light, connection), (connection, light)])
        })
        .fold(
            HashMap::<_, Vec<_>>::new(),
            |mut connections, (light, connection)| {
                connections.entry(light).or_default().push(connection);
                connections
            },
        );

    let grid = build_grid(&adjacency).map_err(|e| e.to_string())?;

    Ok(grid[grid.len() / 2][grid.len() / 2])
}

pub fn get_part_two(_input: &str) -> Result<usize, String> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

    #[test]
    fn test_part_one() {
        assert_eq!(Ok(6), get_part_one(INPUT));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Ok(2), get_part_two(INPUT));
    }
}
