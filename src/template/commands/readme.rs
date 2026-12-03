use std::{fs, process};

use crate::template::readme_benchmarks;
use crate::template::timings::Timings;

pub fn handle() {
    let readme = fs::read_to_string("README.md").unwrap_or_default();
    let timings = match Timings::from_criterion(&readme) {
        Ok(timings) => timings,
        Err(e) => {
            eprintln!("Failed to read benchmark results: {e}");
            process::exit(1);
        }
    };
    match readme_benchmarks::update(timings) {
        Ok(()) => println!("Updated README benchmarks from criterion results."),
        Err(e) => {
            eprintln!("Failed to update README benchmarks: {e:?}");
            process::exit(1);
        }
    }
}
