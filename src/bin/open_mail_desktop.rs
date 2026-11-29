#[path = "../platform/gtk4.rs"]
mod gtk4;
#[path = "../ui_model.rs"]
mod ui_model;

use std::process::ExitCode;

fn main() -> ExitCode {
    match gtk4::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Could not start OPEN Mail desktop: {error}");
            ExitCode::FAILURE
        }
    }
}
