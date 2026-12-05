use std::{
    collections::HashMap,
    env::temp_dir,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Arc,
    time::Duration,
};

use chrono::{DateTime, TimeZone as _, Utc};
use regex::regex;
use reqwest::{Method, blocking::Client, cookie::Jar};

use crate::{
    SESSION_FILE,
    config::{Database, Grade, PuzzlePart, SubmissionCheck, Test},
};
use crate::{aoc_error::AocError, config::Config};

#[derive(Clone, Copy, Debug)]
pub struct Puzzle {
    pub year: i32,
    pub day: u8,
    pub part: PuzzlePart,
}

pub struct Solution {
    command: Command,
    tests: Vec<Test>,
    working_dir: PathBuf,
}

pub struct Aoc {
    client: Client,
    database: Database,
    config: Config,
    working_dir: PathBuf,
    puzzle: Puzzle,
}

impl Solution {
    pub fn new(puzzle: Puzzle, config: &Config, pwd: &Path) -> Result<Self, AocError> {
        let part = config.get_part(puzzle)?;
        let tests = config
            .days
            .get(&puzzle.day)
            .and_then(|i| i.tests.clone())
            .ok_or(AocError::NoTests)?;
        let mut command = Command::new(part.command.clone());
        command.args(part.args.clone());
        command.stdout(Stdio::piped());
        command.stdin(Stdio::piped());
        command.current_dir(pwd);

        Ok(Self {
            command,
            tests,
            working_dir: pwd.to_path_buf(),
        })
    }

    pub fn run_solution(&mut self, input: &str) -> Result<isize, AocError> {
        let mut child = self.command.spawn()?;
        let mut child_input = child.stdin.take().expect("Stdin was setup piped");
        child_input.write_all(input.as_bytes())?;
        drop(child_input);
        let output = child.wait_with_output()?.exit_ok()?;
        let stdout_bytes = output.stdout;
        let mut stdout_bytes_trimmed = stdout_bytes.clone();
        stdout_bytes_trimmed.retain(|&i| i != b'\n' && i != b'\r' && i != b' ' && i != b'\t');

        isize::from_ascii_bytes(&stdout_bytes_trimmed)
            .map_err(|i| AocError::OutputParsing(i, String::from_utf8_lossy_owned(stdout_bytes)))
    }

    pub fn test_solution(&mut self, puzzle_part: PuzzlePart) -> Result<(), AocError> {
        for i in 0..self.tests.len() {
            let test = self.tests.get(i).expect("Iterating within length").clone();
            let input = match (&test.input, &test.file_input) {
                (Some(input), None) => input.clone(),
                (None, Some(path)) => std::fs::read_to_string(self.working_dir.join(path))?,
                (None, None) => return Err(AocError::MissingTestInput { index: i }),
                (Some(_), Some(_)) => return Err(AocError::ExtraTestInput { index: i }),
            };

            let result = self.run_solution(&input)?;
            let expected = test.get_solution(puzzle_part)?;

            match result.cmp(&expected) {
                Grade::Equal => {}
                grade => {
                    return Err(AocError::BadGrade {
                        grade,
                        expected,
                        result,
                    });
                }
            }
        }
        Ok(())
    }
}

impl Puzzle {
    pub fn get_input_url(self) -> String {
        format!(
            "https://adventofcode.com/{}/day/{}/input",
            self.year, self.day
        )
    }

    pub fn get_submit_url(self) -> String {
        format!(
            "https://adventofcode.com/{}/day/{}/answer",
            self.year, self.day
        )
    }

    pub fn get_puzzle_url(self) -> String {
        format!("https://adventofcode.com/{}/day/{}", self.year, self.day)
    }

    pub fn get_release_time(self) -> DateTime<Utc> {
        let est = chrono::FixedOffset::west_opt(5 * 3600).unwrap();
        let est_release = est
            .with_ymd_and_hms(self.year, 12, u32::from(self.day), 0, 0, 0)
            .single()
            .unwrap();

        est_release.with_timezone(&Utc)
    }
}

impl Aoc {
    pub fn new(working_dir: PathBuf, day: u8, part: PuzzlePart) -> Result<Self, AocError> {
        let jar = Arc::new(Jar::default());
        jar.add_cookie_str(
            &format!(
                "session={}; Domain=adventofcode.com",
                fs::read_to_string(SESSION_FILE)?
            ),
            &"https://adventofcode.com".parse::<reqwest::Url>()?,
        );
        let client = Client::builder()
            .user_agent("rust-reqwest, Akari202 aoc library <akaritwo0two@gmail.com>")
            .cookie_provider(jar)
            .timeout(Duration::from_secs(10))
            .build()?;
        let config: Config =
            toml::from_str(&std::fs::read_to_string(working_dir.join("runners.toml"))?)?;
        let year = config.year;
        Ok(Self {
            client,
            database: Database::load_database()?,
            config,
            working_dir,
            puzzle: Puzzle { year, day, part },
        })
    }

    fn fetch_input(&self) -> Result<String, AocError> {
        println!("Making fetch input request to AOC server");
        let url = self.puzzle.get_input_url();
        let response = self
            .client
            .request(Method::GET, url)
            .send()?
            .error_for_status()?;
        Ok(response.text()?)
    }

    pub fn get_or_fetch_input(&mut self) -> Result<String, AocError> {
        match self.database.get_puzzle_input(self.puzzle) {
            None => {
                let now: DateTime<Utc> = Utc::now();
                let release_time = self.puzzle.get_release_time();
                if release_time > now {
                    return Err(AocError::TooEarly {
                        duration: release_time - now,
                    });
                }
                let input = self.fetch_input()?;
                self.database.save_puzzle_input(self.puzzle, &input);
                self.database.save_database()?;
                Ok(input)
            }
            Some(input) => Ok(input.to_string()),
        }
    }

    fn submit_solution(&mut self, solution: isize) -> Result<Grade, AocError> {
        println!("Making submission request to AOC server");
        let url = self.puzzle.get_submit_url();
        let data = HashMap::from([
            ("level", format!("{}", Into::<u8>::into(self.puzzle.part))),
            ("answer", format!("{solution}")),
        ]);
        let response = self
            .client
            .request(Method::POST, url)
            .form(&data)
            .send()?
            .error_for_status()?;
        let feedback = response.text()?;
        self.parse_feedback(&feedback, solution)
    }

    fn parse_feedback(&mut self, feedback: &str, solution: isize) -> Result<Grade, AocError> {
        fn build_unknown_error(feedback: &str) -> AocError {
            let temp_dir = temp_dir();
            if let Ok(mut feedback_file) = File::create(temp_dir.join("aoc-feedback.html"))
                && feedback_file.write_all(feedback.as_bytes()).is_err()
            {
                AocError::UnknownResponse {
                    feedback: "Encountered error tring to write feedback temp file".to_string(),
                }
            } else {
                AocError::UnknownResponse {
                    feedback: format!("{}aoc-feedback.html", temp_dir.display()),
                }
            }
        }

        if feedback.contains("That's the right answer") {
            Ok(Grade::Equal)
        } else if feedback.contains("That's not the right answer; your answer is too low") {
            Ok(Grade::Less)
        } else if feedback.contains("That's not the right answer; your answer is too high") {
            Ok(Grade::Greater)
        } else if feedback.contains("You don't seem to be solving the right level.") {
            println!("Making clarification request to AOC server");
            let url = self.puzzle.get_puzzle_url();
            let response = self
                .client
                .request(Method::GET, url)
                .send()?
                .error_for_status()?;
            let text = response.text()?;
            let re = regex!(r"Your puzzle answer was <code>(\d*)<\/code>");
            #[allow(clippy::or_fun_call)]
            let mut captures = re.captures_iter(&text);

            let correct: isize = captures
                .nth(usize::from(u8::from(self.puzzle.part)) - 1)
                .and_then(|i| i.get(1)) // Change to .get(0) if you want the full match
                .ok_or_else(|| build_unknown_error(feedback))?
                .as_str()
                .parse()
                .map_err(|_| build_unknown_error(feedback))?;

            self.database.save_guess(self.puzzle, correct, Grade::Equal);
            Ok(solution.cmp(&correct))
        } else {
            Err(build_unknown_error(feedback))
        }
    }

    pub fn check_or_submit(&mut self, solution: isize) -> Result<Grade, AocError> {
        match self.database.check_submission(self.puzzle, solution) {
            SubmissionCheck::GoodToSubmit => {
                let grade = self.submit_solution(solution)?;
                self.database.save_guess(self.puzzle, solution, grade);
                self.database.save_database()?;
                Ok(grade)
            }
            SubmissionCheck::Timeout(time_delta) => Err(AocError::AocTimout {
                duration: time_delta,
            }),
            SubmissionCheck::KnownSolution(grade) | SubmissionCheck::StillWrong(grade) => Ok(grade),
            SubmissionCheck::FutureProblem(time_delta) => Err(AocError::TooEarly {
                duration: time_delta,
            }),
        }
    }

    pub fn init_solution(&self) -> Result<Solution, AocError> {
        Solution::new(self.puzzle, &self.config, &self.working_dir)
    }

    pub fn run(&mut self, submit: bool) -> Result<(), AocError> {
        let mut solution = self.init_solution()?;
        println!("Running test cases");
        solution.test_solution(self.puzzle.part)?;
        println!("Test cases pass");
        if submit {
            println!("Running full input");
            let input = self.get_or_fetch_input()?;
            let result = solution.run_solution(&input)?;
            println!("Submitting solution: {result}");
            let grade = self.check_or_submit(result)?;
            match grade {
                Grade::Equal => {
                    println!("The solution is correct!");
                }
                Grade::Less => println!("The solution is incorrect, it is too small"),
                Grade::Greater => println!("The solution is incorrect, it is too big"),
            }
        }

        Ok(())
    }
}
