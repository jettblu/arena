use std::env;
use std::fs;
use std::process;
use color_eyre::eyre::{eyre, Result, WrapErr, OptionExt };

fn main() -> Result<()> {
    color_eyre::install()?;

    let numbers: Vec<i32> = get_numbers_from_path()
        .wrap_err("Unable to parse numbers from provided file path")?;

    let mut result: Vec<i32> = vec![0; numbers.len()];

    for (i, &num) in numbers.iter().enumerate() {
        for q in i..numbers.len() {
            if num < numbers[q] {
                result[i] = q
                    .try_into()
                    .wrap_err("Unable to convert index into i32")?;
                break; 
            }
        }
    }
    println!("Original");
    println!("{:?}", numbers);
    println!("Nextmax");
    println!("{:?}", result);
    Ok(())
}

fn get_numbers_from_path()->Result<Vec<i32>>{
        // snag file path
        let file_path = env::args()
        .nth(1)
        .ok_or_eyre("Missing file path argument. Usage: cargo run -- <path_to_file.txt>")?;

    // read contents to a string
    let contents = fs::read_to_string(&file_path)
        .wrap_err_with(|| format!("Failed to read file '{}'", file_path))?;

    // parse numbers from the string
    let numbers: Vec<i32> = contents
        .split_whitespace()
        .map(|s| {
            s.parse::<i32>()
                .wrap_err_with(|| format!("Failed to parse '{}' as an integer", s))
        })
        .collect::<Result<Vec<i32>>>()?;
    Ok(numbers)
}