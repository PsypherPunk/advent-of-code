use std::fs;

use ::day08::{get_part_one, get_part_two};

fn main() -> Result<(), String> {
    let input = fs::read_to_string("input.txt").expect("Error reading input.txt");

    println!(
        "…what is the password? {}",
        get_part_one(&input)?,
    );

    println!(
        "What is the new password? {}",
        get_part_two(&input)?,
    );

    Ok(())
}
