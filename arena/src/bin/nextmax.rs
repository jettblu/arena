use std::env;
use std::process;
use color_eyre::eyre::{eyre, Result, WrapErr, OptionExt };
use arena::utils::io_helpers;

fn main() -> Result<()> {
    color_eyre::install()?;
    // snag file path
    let file_path = env::args()
        .nth(1)
        .ok_or_eyre("Missing file path argument. Usage: cargo run -- <path_to_file.txt>")?;
    let numbers: Vec<i32> = io_helpers::get_numbers_from_path(file_path)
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