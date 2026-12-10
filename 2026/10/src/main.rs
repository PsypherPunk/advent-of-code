use std::fs;

use ::day10::{get_part_one, get_part_two};

fn main() -> Result<(), String> {
    let input = fs::read_to_string("input.txt").expect("Error reading input.txt");

    println!(
        "What do you get if you multiply these values together? {}",
        get_part_one(&input)?,
    );

    println!(
        "What do you get if you multiply these values together? {}",
        get_part_two(&input)?,
    );

    Ok(())
}
