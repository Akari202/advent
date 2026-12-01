use std::fs::File;
use std::io::Write;
use std::{collections::HashMap, fs::OpenOptions, io::Read};

use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;
use serde::Serialize;

use crate::{DATABASE_FILE, aoc::Puzzle, aoc_error::AocError};

#[derive(Deserialize, Debug, Clone)]
pub struct Config {
    pub year: i32,
    pub days: HashMap<u8, Day>,
}

#[derive(Deserialize, Serialize, Debug, Clone, Default)]
pub struct Database(HashMap<i32, HashMap<u8, DatabasePuzzle>>);

#[derive(Deserialize, Serialize, Debug, Clone, Default)]
pub struct DatabasePuzzle {
    pub input: String,
    pub guesses: (Guesses, Guesses),
}

#[derive(Deserialize, Serialize, Debug, Clone, Default, Copy)]
pub enum Guesses {
    Solved(isize),
    Unsolved {
        less: Option<isize>,
        greater: Option<isize>,
        timestamp: DateTime<Utc>,
    },
    #[default]
    Unattempted,
}

#[derive(Debug, Clone, Default)]
pub enum SubmissionCheck {
    #[default]
    GoodToSubmit,
    Timeout(Duration),
    FutureProblem(Duration),
    KnownSolution(Grade),
    StillWrong(Grade),
}

#[derive(Deserialize, Debug, Clone)]
pub struct Day {
    pub part_one: Part,
    pub part_two: Option<Part>,
    pub tests: Option<Vec<Test>>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Part {
    pub command: String,
    pub args: Vec<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Test {
    pub expected_one: isize,
    pub expected_two: Option<isize>,
    pub input: Option<String>,
    pub file_input: Option<std::path::PathBuf>,
}

#[derive(Clone, Copy, Debug)]
pub enum PuzzlePart {
    One,
    Two,
}

pub type Grade = std::cmp::Ordering;

impl Config {
    pub fn get_part(&self, puzzle: Puzzle) -> Result<&Part, AocError> {
        self.days
            .get(&puzzle.day)
            .ok_or(AocError::DayNotFound { day: puzzle.day })?
            .get_part(puzzle.part)
    }
}
impl Test {
    pub fn get_solution(&self, part: PuzzlePart) -> Result<isize, AocError> {
        match part {
            PuzzlePart::One => Ok(self.expected_one),
            PuzzlePart::Two => self.expected_two.ok_or(AocError::PartTwoNotConfigured),
        }
    }
}

impl Day {
    pub fn get_part(&self, part: PuzzlePart) -> Result<&Part, AocError> {
        match part {
            PuzzlePart::One => Ok(&self.part_one),
            PuzzlePart::Two => self.part_two.as_ref().ok_or(AocError::PartTwoNotConfigured),
        }
    }
}

impl TryFrom<u8> for PuzzlePart {
    type Error = AocError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::One),
            2 => Ok(Self::Two),
            v => Err(AocError::UnknownPart { part: v }),
        }
    }
}

impl From<PuzzlePart> for u8 {
    fn from(val: PuzzlePart) -> Self {
        match val {
            PuzzlePart::One => 1,
            PuzzlePart::Two => 2,
        }
    }
}

impl Database {
    pub fn load_database() -> Result<Self, AocError> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .truncate(false)
            .create(true)
            .open(DATABASE_FILE)?;

        let mut data = Vec::new();
        file.read_to_end(&mut data)?;

        let database: Self = serde_json::from_slice(&data).unwrap_or_default();
        Ok(database)
    }

    pub fn save_database(&self) -> Result<(), AocError> {
        let data = serde_json::to_vec(self)?;
        let mut file = File::create(DATABASE_FILE)?;
        file.write_all(&data)?;
        Ok(())
    }

    pub fn save_puzzle_input(&mut self, puzzle: Puzzle, input: &str) {
        let year_map = self.0.entry(puzzle.year).or_default();
        let entry = year_map.entry(puzzle.day).or_default();
        entry.input = input.to_string();
    }

    pub fn get_puzzle_input(&self, puzzle: Puzzle) -> Option<&str> {
        self.0
            .get(&puzzle.year)
            .and_then(|i| i.get(&puzzle.day).map(|j| j.input.as_ref()))
    }

    pub fn save_guess(&mut self, puzzle: Puzzle, solution: isize, grade: Grade) {
        let year_map = self.0.entry(puzzle.year).or_default();
        let entry = year_map.entry(puzzle.day).or_default();
        let previous = match puzzle.part {
            PuzzlePart::One => &entry.guesses.0,
            PuzzlePart::Two => &entry.guesses.1,
        };

        let new = previous.merge(&Guesses::from_grade(grade, solution));

        match puzzle.part {
            PuzzlePart::One => entry.guesses.0 = new,
            PuzzlePart::Two => entry.guesses.1 = new,
        }
    }

    pub fn check_submission(&mut self, puzzle: Puzzle, solution: isize) -> SubmissionCheck {
        let now: DateTime<Utc> = Utc::now();
        let release_time = puzzle.get_release_time();
        if release_time > now {
            return SubmissionCheck::FutureProblem(release_time - now);
        }

        let year_map = self.0.entry(puzzle.year).or_default();
        let entry = year_map.entry(puzzle.day).or_default();
        let guess = match puzzle.part {
            PuzzlePart::One => &entry.guesses.0,
            PuzzlePart::Two => &entry.guesses.1,
        };
        match guess {
            Guesses::Solved(correct) => SubmissionCheck::KnownSolution(correct.cmp(&solution)),
            Guesses::Unsolved {
                less,
                greater,
                timestamp,
            } => {
                if let Some(less) = less
                    && &solution <= less
                {
                    return SubmissionCheck::StillWrong(Grade::Less);
                }
                if let Some(greater) = greater
                    && &solution >= greater
                {
                    return SubmissionCheck::StillWrong(Grade::Greater);
                }
                if now - timestamp < Duration::minutes(5) {
                    SubmissionCheck::Timeout(Duration::minutes(5) - (now - timestamp))
                } else {
                    SubmissionCheck::GoodToSubmit
                }
            }
            Guesses::Unattempted => SubmissionCheck::GoodToSubmit,
        }
    }
}

impl Guesses {
    pub fn from_grade(grade: Grade, solution: isize) -> Self {
        let now: DateTime<Utc> = Utc::now();
        match grade {
            Grade::Less => Self::Unsolved {
                less: Some(solution),
                greater: None,
                timestamp: now,
            },
            Grade::Equal => Self::Solved(solution),
            Grade::Greater => Self::Unsolved {
                less: None,
                greater: Some(solution),
                timestamp: now,
            },
        }
    }

    pub fn merge(&self, other: &Self) -> Self {
        match self {
            Self::Solved(_) => *self,
            Self::Unsolved {
                less,
                greater,
                timestamp,
            } => match other {
                Self::Solved(_) => *other,
                Self::Unsolved {
                    less: other_less,
                    greater: other_greater,
                    timestamp: other_timestamp,
                } => Self::Unsolved {
                    less: less.zip(*other_less).map(|(i, j)| i.max(j)),
                    greater: greater.zip(*other_greater).map(|(i, j)| i.min(j)),
                    timestamp: *timestamp.max(other_timestamp),
                },
                Self::Unattempted => *self,
            },
            Self::Unattempted => *other,
        }
    }
}
