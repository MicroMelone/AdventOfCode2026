use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::error::Error;

// The 2 parts only work seperately, not simultaneously
fn main() -> Result<(), Box<dyn Error>> {
    // Read input file
    let file_path = Path::new("./src/input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let mut input_vec: Vec<char> = Vec::new();
    
    for result in reader.lines() {
        input_vec = result?.chars().collect();
    }

    // Part 1
    let order_string = "roygbv";
    let waypoint_order: Vec<char> = order_string.chars().collect();
    let mut total_distance: i32 = 0;
    let mut current_waypoint: char = 'r';

    // The 3 extra lines for Part 2 
    let longest_order_string = "rvbgyo";
    let longest_waypoint_order: Vec<char> = longest_order_string.chars().collect();
    radsort::sort_by_cached_key(&mut input_vec, |item| longest_waypoint_order.iter().position(|&r| r == *item).unwrap());

    // commonly used code
    for next_waypoint in input_vec {
        if next_waypoint == current_waypoint {
            total_distance += 6;
        } else {
            let current_waypoint_index = waypoint_order.iter().position(|&r| r == current_waypoint).unwrap() as i32;
            let next_waypoint_index = waypoint_order.iter().position(|&r| r == next_waypoint).unwrap() as i32; 
            let difference: i32 = next_waypoint_index - current_waypoint_index;
            if difference < 0 {
                let distance = 6 + difference;
                total_distance += distance;
            } else {
                total_distance += difference;
            }
        }
        current_waypoint = next_waypoint;
    }

    // println!("--- Day 2 | Part 1 ---");
    println!("--- Day 2 | Part 2 ---");
    println!("{}", total_distance);
    Ok(())
}
