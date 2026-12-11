use std::fs;

use ::day11::{get_part_one, get_part_two};

fn main() -> Result<(), String> {
    let input = fs::read_to_string("input.txt").expect("Error reading input.txt");

    println!(
        "What location ID does the logistics software report for item number 2026? {}",
        get_part_one(&input)?,
    );

    println!(
        "How many location IDs produce item number 2026? {}",
        get_part_two(&input)?,
    );

    Ok(())
}
