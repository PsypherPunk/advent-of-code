use std::fs;

use ::day04::{get_part_one, get_part_two};

fn main() -> Result<(), String> {
    let input = fs::read_to_string("input.txt").expect("Error reading input.txt");

    println!(
        "What is the total number of required instructions? {}",
        get_part_one(&input),
    );

    println!(
        "What is the fewest number of instructions required to reprint the single giant barcode? {}",
        get_part_two(&input),
    );

    Ok(())
}
