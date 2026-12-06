use std::collections::HashMap;
use std::iter::successors;

use num_complex::Complex;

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

/// [`build_grid`] lays the lights out in an arbitrary orientation, so
/// the correct one differs by a rotation, an optional reflection and a
/// translation.
///
/// Light IDs 1 and 2 fix the transform; dividing the required offset
/// between them by the grid offset gives the rotation, trying first
/// without and then with a reflection. Light ID 3 confirms the choice,
/// since a wrong guess would put it in the wrong place.
///
/// Finally the same transform is applied to light ID 2026's offset
/// from light ID 1.
pub fn get_part_two(input: &str) -> Result<String, String> {
    let adjacency = manual::instructions(input)
        .map_err(|error| error.to_string())?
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

    let grid = build_grid(&adjacency).map_err(|error| error.to_string())?;

    let position_of = |light_id: usize| {
        grid.iter()
            .enumerate()
            .find_map(|(row_index, row)| {
                row.iter()
                    .position(|&light| light == light_id)
                    .map(|column_index| (column_index, row_index))
            })
            .ok_or_else(|| format!("light {light_id} not found in grid"))
            .and_then(|(column_index, row_index)| {
                Ok(Complex::new(
                    isize::try_from(column_index).map_err(|error| error.to_string())?,
                    isize::try_from(row_index).map_err(|error| error.to_string())?,
                ))
            })
    };

    let [required_one, required_two, required_three] =
        [(47, 30), (29, 59), (56, 35)].map(|(x, y)| Complex::new(x, y));

    let grid_one = position_of(1)?;
    let grid_to_two = position_of(2)? - grid_one;
    let grid_to_three = position_of(3)? - grid_one;
    let grid_to_target = position_of(2026)? - grid_one;

    let required_to_two = required_two - required_one;
    let required_to_three = required_three - required_one;

    let reflected = |reflect: bool, offset: Complex<_>| {
        if reflect { offset.conj() } else { offset }
    };

    // Try without, then with, a reflection; keep the one where light 3 also lands correctly.
    let (reflect, rotation) = [false, true]
        .into_iter()
        .find_map(|reflect| {
            let rotation = required_to_two / reflected(reflect, grid_to_two);
            (rotation * reflected(reflect, grid_to_three) == required_to_three)
                .then_some((reflect, rotation))
        })
        .ok_or("no rotation or reflection maps the grid onto the required positions")?;

    let target = required_one + rotation * reflected(reflect, grid_to_target);

    Ok(format!("{},{}", target.re, target.im))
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
}
