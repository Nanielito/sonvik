mod args;

use sonvik::RunOutcome;
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    match args::parse(env::args_os().skip(1))
        .and_then(|options| sonvik::run(options).map_err(|error| error.to_string()))
    {
        Ok(RunOutcome::Passed { status, duration }) => {
            println!("PASS {status} ({} ms)", duration.as_millis());
            ExitCode::SUCCESS
        }
        Ok(RunOutcome::AssertionFailed {
            expected,
            actual,
            duration,
        }) => {
            println!(
                "FAIL expected {expected}, received {actual} ({} ms)",
                duration.as_millis()
            );
            ExitCode::from(1)
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}
