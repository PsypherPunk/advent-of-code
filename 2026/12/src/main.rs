use std::fs;

use ::day12::get_part_one;

fn main() -> Result<(), String> {
    let input = fs::read_to_string("input.txt").expect("Error reading input.txt");

    println!(
        "…what is the fewest steps required to get from any empty space in the leftmost column to any empty space in the rightmost column? {}",
        get_part_one(&input)?,
    );

    Ok(())
}
