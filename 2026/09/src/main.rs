use std::fs;

use ::day09::{get_part_one, get_part_two};

fn main() -> Result<(), String> {
    let input = fs::read_to_string("input.txt").expect("Error reading input.txt");

    println!(
        "How many microseconds would it take to print a partially-repaired mainboard with as many traces as you can deduce? {}",
        get_part_one(&input)?,
    );

    println!(
        "How many microseconds would it take to print? {}",
        get_part_two(&input)?,
    );

    Ok(())
}
