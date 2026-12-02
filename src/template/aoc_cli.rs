/// Wrapper module around the "aoc-cli" command-line.
use std::{
    fmt::Display,
    process::{Command, Output, Stdio},
};

use crate::template::{Day, create_parent_dir, get_data_path};

#[derive(Debug)]
pub enum AocCommandError {
    CommandNotFound,
    CommandNotCallable,
    BadExitStatus(Output),
    Io(std::io::Error),
}

impl Display for AocCommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AocCommandError::CommandNotFound => write!(f, "aoc-cli is not present in environment."),
            AocCommandError::CommandNotCallable => write!(f, "aoc-cli could not be called."),
            AocCommandError::BadExitStatus(_) => {
                write!(f, "aoc-cli exited with a non-zero status.")
            }
            AocCommandError::Io(e) => write!(f, "could not create data directory: {e}"),
        }
    }
}

pub fn check() -> Result<(), AocCommandError> {
    Command::new("aoc")
        .arg("-V")
        .output()
        .map_err(|_| AocCommandError::CommandNotFound)?;
    Ok(())
}

pub fn read(year: u16, day: Day) -> Result<Output, AocCommandError> {
    let puzzle_path = get_data_path(year, "puzzles", day, ".md");

    let args = build_args(
        "read",
        &[
            "--description-only".into(),
            "--puzzle-file".into(),
            puzzle_path,
        ],
        year,
        day,
    );

    call_aoc_cli(&args)
}

pub fn download(year: u16, day: Day) -> Result<Output, AocCommandError> {
    let input_path = get_data_path(year, "inputs", day, ".txt");
    let puzzle_path = get_data_path(year, "puzzles", day, ".md");

    create_parent_dir(&input_path).map_err(AocCommandError::Io)?;
    create_parent_dir(&puzzle_path).map_err(AocCommandError::Io)?;

    let args = build_args(
        "download",
        &[
            "--overwrite".into(),
            "--input-file".into(),
            input_path.to_string(),
            "--puzzle-file".into(),
            puzzle_path.to_string(),
        ],
        year,
        day,
    );

    let output = call_aoc_cli(&args)?;
    println!("---");
    println!("🎄 Successfully wrote input to \"{}\".", input_path);
    println!("🎄 Successfully wrote puzzle to \"{}\".", puzzle_path);
    Ok(output)
}

pub fn submit(year: u16, day: Day, part: u8, result: &str) -> Result<Output, AocCommandError> {
    // workaround: the argument order is inverted for submit.
    let mut args = build_args("submit", &[], year, day);
    args.push(part.to_string());
    args.push(result.to_string());
    call_aoc_cli(&args)
}

fn build_args(command: &str, args: &[String], year: u16, day: Day) -> Vec<String> {
    let mut cmd_args = args.to_vec();
    cmd_args.append(&mut vec![
        "--year".into(),
        year.to_string(),
        "--day".into(),
        day.to_string(),
        command.into(),
    ]);

    cmd_args
}

fn call_aoc_cli(args: &[String]) -> Result<Output, AocCommandError> {
    // println!("Calling >aoc with: {}", args.join(" "));
    let output = Command::new("aoc")
        .args(args)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|_| AocCommandError::CommandNotCallable)?;

    if output.status.success() {
        Ok(output)
    } else {
        Err(AocCommandError::BadExitStatus(output))
    }
}
