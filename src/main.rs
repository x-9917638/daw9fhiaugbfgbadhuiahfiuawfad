mod ast;
mod cli;
mod interpreter;

use std::io::{Read, stdin};

use crate::{cli::Cli, grammar::ProgramParser};
use lalrpop_util::lalrpop_mod;

use interpreter::Interpreter;

lalrpop_mod!(
    #[allow(clippy::pedantic)]
    #[rustfmt::skip]
    grammar
);

fn main() {
    let cli = Cli::parse();
    let source = match cli.file_path {
        Some(p) => match std::fs::read(p).map(|b| String::from_utf8(b).unwrap()) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        None => {
            println!("No file specified, reading stdin.");
            let mut buf = Vec::new();
            stdin().read_to_end(&mut buf).unwrap();
            String::from_utf8(buf).unwrap()
        }
    };

    let parser = ProgramParser::new();
    let program = parser.parse(&source).unwrap_or_else(|e| {
        eprintln!("Parse error: {e}");
        std::process::exit(1);
    });

    let mut interp = Interpreter::new();
    if let Err(e) = interp.run(&program) {
        eprintln!("Runtime error: {e}");
        std::process::exit(1);
    }
}
