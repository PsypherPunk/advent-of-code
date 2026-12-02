use std::fs;

use ::day02::{get_part_one, get_part_two};

fn main() -> Result<(), String> {
    let input = fs::read_to_string("input.txt").expect("Error reading input.txt");

    println!(
        "Starting at a red waypoint, what distance would the program cause the robot to travel? {}",
        get_part_one(&input)?,
    );

    println!(
        "…what distance would the rearranged program cause the robot to travel? {}",
        get_part_two(&input)?,
    );

    Ok(())
}
