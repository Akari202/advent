#![feature(int_from_ascii, exit_status_error)]
use std::env::current_dir;
use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::aoc::Aoc;
use crate::aoc_error::AocError;

mod aoc;
mod aoc_error;
mod config;

pub static DATABASE_FILE: &str = "/Users/akari/.cache/aoc-database.json";
pub static SESSION_FILE: &str = "/Users/akari/.config/aoc-session.txt";

#[derive(Parser)]
#[command(
    name = "aoc",
    version,
    about = "Run advent of code solutions with tests and automatic solutions in any language."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    /// The directory to run in and where to look for runners.toml.
    #[arg(short, long)]
    directory: Option<PathBuf>,
    /// The AOC day.
    day: u8,
    /// The problem part.
    part: u8,
}

#[derive(Subcommand, PartialEq, PartialOrd, Ord, Eq)]
enum Command {
    /// Test a solution.
    /// This will succesivley try all test cases until one fails.
    Test,
    /// Submit a solution to AOC.
    /// All test cases will be checked before submitting.
    /// Additionally the computed solution will be checked against cached previous results.
    Submit,
}

fn main() -> Result<(), AocError> {
    let cli = Cli::parse();
    let working_dir = cli.directory.unwrap_or(current_dir()?);
    let mut aoc = Aoc::new(working_dir, cli.day, cli.part.try_into()?)?;

    match aoc.run(cli.command == Command::Submit) {
        Ok(_) => Ok(()),
        Err(AocError::OutputParsing(parse_error, output)) => {
            println!("Parsing error: {parse_error}");
            println!("\nOutput:\n{output}");
            Ok(())
        }
        Err(e) => Err(e),
    }
}
