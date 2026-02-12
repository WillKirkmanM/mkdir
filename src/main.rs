use std::env;
use std::fs;
use std::process;

fn main() {
    // 1. Collect command-line arguments
    let args: Vec<String> = env::args().collect();

    // 2. Check if a path was provided
    if args.len() < 2 {
        eprintln!("Usage: mkdir_rust <directory_name>");
        process::exit(1);
    }

    let path = &args[1];

    // 3. Attempt to create the directory
    match fs::create_dir(path) {
        Ok(_) => println!("Successfully created directory: {}", path),
        Err(e) => {
            eprintln!("Error creating directory '{}': {}", path, e);
            process::exit(1);
        }
    }
}
