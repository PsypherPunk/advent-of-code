use std::fs;

use ::day01::{get_part_one, get_part_two};

fn main() -> Result<(), String> {
    let input = fs::read_to_string("input.txt").expect("Error reading input.txt");

    println!(
        "What do you get if you multiply together the three IDs which appear most often? {}",
        get_part_one(&input)?,
    );

    println!(
        "What do you get if you multiply together the three IDs which appear least often? {}",
        get_part_two(&input)?,
    );

    Ok(())
}
