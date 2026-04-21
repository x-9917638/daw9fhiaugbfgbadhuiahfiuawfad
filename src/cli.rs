use std::path::PathBuf;

pub struct Cli {
    pub file_path: Option<PathBuf>,
}

impl Cli {
    pub fn parse() -> Self {
        let argv: Vec<String> = std::env::args().collect();
        let argc = argv.len();

        if argc > 2 {
            eprintln!("Got {} arguments, expected 2.", argc);
            std::process::exit(1);
        }

        if argc == 2 {
            if argv[1] == "-h" || argv[1] == "--help" {
                println!("Usage: {} [options] [FILE]", argv[0]);
                println!("Intepret tinylang content in FILE, or standard input.");
                println!("\nArguments:\n  FILE  The file containing tinylang content");
                println!("\nOptions:\n  -h, --help  Print this help");
                std::process::exit(0)
            }
            return Self {
                file_path: Some(PathBuf::from(&argv[1])),
            };
        } else {
            return Self { file_path: None };
        };
    }
}
