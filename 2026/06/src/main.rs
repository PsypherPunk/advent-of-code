use std::fs;

use ::day06::{get_part_one, get_part_two};

fn main() -> Result<(), String> {
    let input = fs::read_to_string("input.txt").expect("Error reading input.txt");

    println!(
        "What is the ID of the light which is exactly in the middle of the grid? {}",
        get_part_one(&input)?,
    );

    println!(
        "…what are the coordinates of the light with ID 2026? {}",
        get_part_two(&input)?,
    );

    Ok(())
}
