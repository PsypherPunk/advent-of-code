use std::collections::HashMap;

fn get_id_counts(input: &str) -> Result<HashMap<usize, usize>, String> {
    let mut id_counts = HashMap::new();

    for line in input.lines() {
        match line.parse::<usize>() {
            Ok(num) => {
                *id_counts.entry(num).or_insert(0) += 1;
            }
            Err(e) => return Err(e.to_string()),
        }
    }

    Ok(id_counts)
}

pub fn get_part_one(input: &str) -> Result<usize, String> {
    let id_counts = get_id_counts(input)?;

    let mut id_counts = id_counts.into_iter().collect::<Vec<_>>();
    id_counts.sort_by(|a, b| b.1.cmp(&a.1));

    Ok(id_counts.into_iter().take(3).map(|(id, _)| id).product())
}

pub fn get_part_two(input: &str) -> Result<usize, String> {
    let id_counts = get_id_counts(input)?;

    let mut id_counts = id_counts.into_iter().collect::<Vec<_>>();
    id_counts.sort_by_key(|a| a.1);

    Ok(id_counts.into_iter().take(3).map(|(id, _)| id).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;

    #[test]
    fn test_part_one() {
        assert_eq!(Ok(186276), get_part_one(INPUT));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(Ok(193050), get_part_two(INPUT));
    }
}
