use std::fs;

use ::day03::{get_part_one, get_part_two};

fn main() -> Result<(), String> {
    let input = fs::read_to_string("input.txt").expect("Error reading input.txt");

    println!(
        "How many squares does the map contain? {}",
        get_part_one(&input),
    );

    println!(
        "…how many squares does the map contain? {}",
        get_part_two(&input),
    );

    Ok(())
}
