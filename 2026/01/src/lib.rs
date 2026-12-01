use std::collections::HashMap;

pub fn get_part_one(input: &str) -> Result<usize, String> {
    let mut id_counts = HashMap::new();

    let _x = input
        .lines()
        .map(|line| match line.parse::<usize>() {
            Ok(num) => {
                id_counts.insert(num, id_counts.get(&num).unwrap_or(&0) + 1);
                Ok(())
            }
            Err(e) => Err(e.to_string()),
        })
        .collect::<Result<Vec<()>, String>>()?;

    let mut id_counts = id_counts.into_iter().collect::<Vec<_>>();
    id_counts.sort_by(|a, b| b.1.cmp(&a.1));

    Ok(id_counts.into_iter().take(3).map(|(id, _)| id).product())
}

pub fn get_part_two(_input: &str) -> Result<usize, String> {
    Ok(0)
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
        assert_eq!(Ok(2), get_part_two(INPUT));
    }
}
