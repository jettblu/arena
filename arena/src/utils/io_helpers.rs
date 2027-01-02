use std::env;
use std::fs;
use std::path;
use color_eyre::eyre::{Result, WrapErr, ContextCompat};

pub fn get_numbers_from_path(file_path:String)->Result<Vec<i32>>{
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


fn get_local_bin_files() -> Result<Vec<(String, path::PathBuf)>> {
    let bin_dir = path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("bin");
    let mut files = Vec::new();

    let entries = fs::read_dir(&bin_dir)
        .wrap_err_with(|| format!("Failed to read src/bin directory: {}", bin_dir.display()))?;

    for entry in entries {
        let entry = entry.wrap_err("Failed to read directory entry")?;
        let path = entry.path();
        if path.is_file() {
            let name = entry
                .file_name()
                .into_string()
                .ok()
                .wrap_err_with(|| format!("Invalid UTF-8 file name at: {}", path.display()))?;

            files.push((name, path));
        }
    }

    Ok(files)
}