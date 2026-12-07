use std::fs;

use ::day07::{get_part_one, get_part_two};

fn main() -> Result<(), String> {
    let input = fs::read_to_string("input.txt").expect("Error reading input.txt");

    println!(
        "What are the coordinates of the SHOVEL? {}",
        get_part_one(&input)?,
    );

    println!(
        "What are the coordinates of the X? {}",
        get_part_two(&input)?,
    );

    Ok(())
}
