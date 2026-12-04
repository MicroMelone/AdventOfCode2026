use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::error::Error;
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = Path::new("./src/input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let mut total_sum = 0;
    let mut numbers_count = HashMap::new();

    for result in reader.lines() {
        let line = result?;

        let number: i32 = match line.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                eprintln!("error with: {}", line.trim());
                continue;
            }
        };
        numbers_count.entry(number.to_string()).and_modify(|count| *count += 1).or_insert(1);
    }
    let mut numbers_count_vec: Vec<_> = numbers_count.iter().collect();
    numbers_count_vec.sort_by(|a, b| b.1.cmp(a.1));
    let rank_1 = numbers_count_vec[0];
    let rank_2 = numbers_count_vec[1];
    let rank_3 = numbers_count_vec[2];
    let product = rank_1.0.parse::<i32>().unwrap() * rank_2.0.parse::<i32>().unwrap() * rank_3.0.parse::<i32>().unwrap();
    println!("--- Day 1 | Part 1 ---");
    println!("Rank 1: {} with {}", rank_1.0, rank_1.1);
    println!("Rank 2: {} with {}", rank_2.0, rank_2.1);
    println!("Rank 3: {} with {}", rank_3.0, rank_3.1);
    println!("Product of the 3: {}", product);

    numbers_count_vec.reverse();
    let rev_rank_1 = numbers_count_vec[0];
    let rev_rank_2 = numbers_count_vec[1];
    let rev_rank_3 = numbers_count_vec[2];
    let rev_product = rev_rank_1.0.parse::<i32>().unwrap() * rev_rank_2.0.parse::<i32>().unwrap() * rev_rank_3.0.parse::<i32>().unwrap();
    println!("--- Day 1 | Part 2 ---");
    println!("Reverse Rank 1: {} with {}", rev_rank_1.0, rev_rank_1.1);
    println!("Reverse Rank 2: {} with {}", rev_rank_2.0, rev_rank_2.1);
    println!("Reverse Rank 3: {} with {}", rev_rank_3.0, rev_rank_3.1);
    println!("Reverse Product of the 3: {}", rev_product);

    Ok(())
}

