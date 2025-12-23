use std::env;
use crate::types::PlumError;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Start,
    Help,
    Version,
}

/// Parses command-line arguments and returns the appropriate command
pub fn parse_args() -> Result<Command, PlumError> {
    let args: Vec<String> = env::args().collect();

    // If no arguments provided, default to help
    if args.len() < 2 {
        return Ok(Command::Help);
    }
    match args[1].as_str() {
        "start" => Ok(Command::Start),
        "help" | "-h" | "--help" => Ok(Command::Help),
        "version" | "-v" | "--version" => Ok(Command::Version),
        cmd => Err(PlumError::new(&format!(
            "Unknown command: '{}'. Use 'plum help' for usage information.",
            cmd
        ))),
    }
}

/// Displays help information for the CLI
pub fn print_help() {
    println!("Plum CLI - An interactive command-line interface");
    println!();
    println!("USAGE:");
    println!("    plum <COMMAND>");
    println!();
    println!("COMMANDS:");
    println!("    start       Start the interactive Plum CLI application");
    println!("    help        Display this help message");
    println!("    version     Display version information");
    println!();
    println!("EXAMPLES:");
    println!("    plum start      Launch the interactive application");
    println!("    plum help       Show this help message");
}

/// Displays version information
pub fn print_version() {
    println!("Plum CLI version {}", env!("CARGO_PKG_VERSION"));
}
