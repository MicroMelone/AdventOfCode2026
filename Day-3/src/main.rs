use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = Path::new("./src/input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    const ARRAY_SIZE: usize = 141;
    let mut forest_grid: [[char; ARRAY_SIZE]; ARRAY_SIZE] = [['.'; ARRAY_SIZE]; ARRAY_SIZE];
    
    let mut i = 0;
    for line in reader.lines() {
        forest_grid[i] = line?.chars().collect::<Vec<char>>().try_into().unwrap();
        i += 1;
    }

    let mut total_squares = 0;
    for row in 0..ARRAY_SIZE-1 { // no need to check the last row and col as they cannot make new squares
        for col in 0..ARRAY_SIZE-1 {
            let forest_node: char = forest_grid[row][col];
            if forest_node == '#' {
                let highest_row_or_col = if col > row { col } else { row };
                let starting_point = 1;
                let ending_point = ARRAY_SIZE - highest_row_or_col;

                for i in starting_point..ending_point {
                    if forest_grid[row][col+i] == '#' 
                    && forest_grid[row+i][col] == '#' 
                    && forest_grid[row+i][col+i] == '#' {
                        // println!("Square found at [{},{}] and [{},{}]",row, col, row+i, col+i);
                        total_squares += 1;
                    }
                }
            }
        }
    }

    println!("{}", total_squares);

    Ok(())
}
