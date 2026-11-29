use std::{env, path::Path, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.is_empty() || (args.len() == 1 && args[0] == "--help") {
        println!(
            "open_mail {}\nUsage: open_mail inventory <directory>\nRead-only local .eml inventory.",
            env!("CARGO_PKG_VERSION")
        );
        return ExitCode::SUCCESS;
    }
    if args.len() == 1 && args[0] == "--version" {
        println!("open_mail {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if args.len() == 2 && args[0] == "inventory" {
        match open_mail::inventory(Path::new(&args[1])) {
            Ok(messages) => {
                for message in messages {
                    // Debug formatting avoids raw terminal control characters.
                    println!("{} bytes\t{:?}", message.bytes, message.path);
                }
                return ExitCode::SUCCESS;
            }
            Err(error) => eprintln!("Inventory failed: {error}"),
        }
    } else {
        eprintln!("Invalid command. Use --help.");
    }
    ExitCode::FAILURE
}
