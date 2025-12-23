use plum::{print_help, parse_args, print_version, Command, Application};

fn main() {
    let command = match parse_args() {
        Ok(cmd) => cmd,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };

    
    // Handle the command
    match command {
        Command::Start => {
            let mut app = Application::new();
            if let Err(e) = app.run() {
                eprintln!("Application error: {}", e);
                std::process::exit(1);
            }
        }
        Command::Help => {
            print_help();
        }
        Command::Version => {
            print_version();
        }
    }
}

