use std::{
    fs::{File, OpenOptions},
    io::Write,
    process,
};

use crate::template::{Day, create_parent_dir, get_data_path, get_path_for_solution};

const MODULE_TEMPLATE: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/template.txt"));

const LAST_DAY_MODULE_TEMPLATE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/template_last_day.txt"
));

fn safe_create_file(path: &str, overwrite: bool) -> Result<File, std::io::Error> {
    create_parent_dir(path)?;
    let mut file = OpenOptions::new();
    if overwrite {
        file.create(true);
    } else {
        file.create_new(true);
    }
    file.truncate(true).write(true).open(path)
}

fn create_file(path: &str) -> Result<File, std::io::Error> {
    create_parent_dir(path)?;
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
}

pub fn handle(year: u16, day: Day, overwrite: bool) {
    let input_path = get_data_path(year, "inputs", day, ".txt");
    let example_path = get_data_path(year, "examples", day, ".txt");
    let module_path = get_path_for_solution(year, day);

    let mut file = match safe_create_file(&module_path, overwrite) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Failed to create module file: {e}");
            process::exit(1);
        }
    };

    let template = if day.has_part_two(year) {
        MODULE_TEMPLATE
    } else {
        LAST_DAY_MODULE_TEMPLATE
    };

    match file.write_all(
        template
            .replace("%YEAR%", &year.to_string())
            .replace("%DAY_NUMBER%", &day.as_u8().to_string())
            .as_bytes(),
    ) {
        Ok(()) => {
            println!("Created module file \"{}\"", module_path);
        }
        Err(e) => {
            eprintln!("Failed to write module contents: {e}");
            process::exit(1);
        }
    }

    match create_file(&input_path) {
        Ok(_) => {
            println!("Created empty input file \"{}\"", input_path);
        }
        Err(e) => {
            eprintln!("Failed to create input file: {e}");
            process::exit(1);
        }
    }

    match create_file(&example_path) {
        Ok(_) => {
            println!("Created empty example file \"{}\"", example_path);
        }
        Err(e) => {
            eprintln!("Failed to create example file: {e}");
            process::exit(1);
        }
    }

    println!("---");
    println!("🎄 Type `cargo solve {day} --year {year}` to run your solution.");
}
