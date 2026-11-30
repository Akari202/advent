use chrono::Duration;
use std::{io, num, process};
use thiserror::Error;

use crate::{aoc::Puzzle, config::Grade};

#[derive(Debug, Error)]
pub enum AocError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    #[error("Database read error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Config read error: {0}")]
    Toml(#[from] toml::de::Error),

    #[error("Request error: {0}")]
    Reqwest(#[from] reqwest::Error),

    #[error("Failed to parse url: {0}")]
    UrlParse(#[from] url::ParseError),

    #[error("Cannot parse solution output: {0}\nOutput:\n{1}")]
    OutputParsing(num::ParseIntError, String),

    #[error("Integer parsing error: {0}")]
    IntParsing(#[from] num::ParseIntError),

    #[error("The solution failed to execute successfully: {0}")]
    SolutionCrashed(#[from] process::ExitStatusError),

    #[error("No tests provided")]
    NoTests,

    #[error("Aoc puzzles only have two parts, found: {part}")]
    UnknownPart { part: u8 },

    #[error("Test case {index} has no input or input_file specified")]
    MissingTestInput { index: usize },

    #[error("Test case {index} has both input and input_file specified")]
    ExtraTestInput { index: usize },

    #[error("Day {day} not found in config")]
    DayNotFound { day: u8 },

    #[error("Part two has no configuration")]
    PartTwoNotConfigured,

    #[error("Non passing grade: {grade:?}, expected {expected}, found {result}")]
    BadGrade {
        grade: Grade,
        expected: isize,
        result: isize,
    },

    #[error("Puzzle input not in database: {puzzle:?}")]
    PuzzleInputNotFound { puzzle: Puzzle },

    #[error("Unknown response from AOC, feedback written to file://{feedback}")]
    UnknownResponse { feedback: String },

    #[error("The database entry for the given puzzle doesnt grade the same")]
    DatabaseMissmatch,

    #[error("Too soon to submit, wait {duration}")]
    AocTimout { duration: Duration },

    #[error("That puzzle hasn't come out yet, wait {duration}")]
    TooEarly { duration: Duration },
}
