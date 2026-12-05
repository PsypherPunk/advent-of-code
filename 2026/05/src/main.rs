use std::fs;

use ::day05::{get_part_one, get_part_two};

fn main() -> Result<(), String> {
    let input = fs::read_to_string("input.txt").expect("Error reading input.txt");

    println!(
        "…what is the sum of every number reachable in at most three button presses? {}",
        get_part_one(&input)?,
    );

    println!(
        "What is the sum of every number reachable in any number of button presses? {}",
        get_part_two(&input)?,
    );

    Ok(())
}
