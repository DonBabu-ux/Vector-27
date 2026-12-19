//! Emits the Batch 0–2 workspace audit manifest as JSON.

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    match vector27_verify::verify_workspace() {
        Ok(manifest) => {
            match serde_json::to_string_pretty(&manifest) {
                Ok(json) => println!("{json}"),
                Err(error) => {
                    eprintln!("failed to serialize workspace manifest: {error}");
                    return ExitCode::FAILURE;
                }
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("workspace verification failed: {error}");
            ExitCode::FAILURE
        }
    }
}
