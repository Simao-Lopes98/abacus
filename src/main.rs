mod error;
mod eval;
mod format;
mod lexer;
mod parser;

use std::path::PathBuf;
use std::process::ExitCode;

use rustyline::DefaultEditor;
use rustyline::error::ReadlineError;

use error::Error;
use eval::{CONSTANTS, Env, FUNCTIONS};

const PROMPT: &str = "> ";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        repl()
    } else {
        one_shot(&args.join(" "))
    }
}

/// Evaluates a single expression given on the command line.
fn one_shot(line: &str) -> ExitCode {
    match Env::default().run(line) {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            if let Some(pos) = e.pos {
                eprintln!("  {line}");
                eprintln!("  {}^", " ".repeat(pos));
            }
            ExitCode::FAILURE
        }
    }
}

/// `~/.abacus_history`; Windows usually has no `HOME`, so fall back to `USERPROFILE`.
fn history_path() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|h| PathBuf::from(h).join(".abacus_history"))
}

fn repl() -> ExitCode {
    let mut rl = match DefaultEditor::new() {
        Ok(rl) => rl,
        Err(e) => {
            eprintln!("error: cannot start line editor: {e}");
            return ExitCode::FAILURE;
        }
    };
    let history = history_path();
    if let Some(path) = &history {
        let _ = rl.load_history(path);
    }

    println!("abacus — engineering calculator. Type 'help' for help, 'quit' to exit.");
    let mut env = Env::default();

    loop {
        let line = match rl.readline(PROMPT) {
            Ok(line) => line,
            Err(ReadlineError::Interrupted) => continue,
            Err(ReadlineError::Eof) => break,
            Err(e) => {
                eprintln!("error: {e}");
                break;
            }
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let _ = rl.add_history_entry(line);

        match line {
            "quit" | "exit" => break,
            "help" => print_help(),
            "vars" => print_vars(&env),
            _ => match env.run(line) {
                Ok(out) => println!("{out}"),
                Err(e) => print_error(&e),
            },
        }
    }

    if let Some(path) = &history {
        let _ = rl.save_history(path);
    }
    ExitCode::SUCCESS
}

fn print_error(e: &Error) {
    if let Some(pos) = e.pos {
        println!("{}^", " ".repeat(PROMPT.chars().count() + pos));
    }
    println!("error: {e}");
}

fn print_vars(env: &Env) {
    if let Some(ans) = env.ans {
        println!("ans = {}", format::eng(ans));
    }
    for (name, value) in &env.vars {
        println!("{name} = {}", format::eng(*value));
    }
}

fn print_help() {
    let functions: Vec<&str> = FUNCTIONS.iter().map(|(n, _)| *n).collect();
    let constants: Vec<&str> = CONSTANTS.iter().map(|(n, _)| *n).collect();
    println!(
        "\
Prefixes (attached to a number):
  f=1e-15  p=1e-12  n=1e-9  u/µ=1e-6  m=1e-3  k/K=1e3  M=1e6  G=1e9  T=1e12
  e.g. 4.7k  100n  2.2u  1e3k

Operators:   + - * / % ^  and ( )
Functions:   {}
Constants:   {}
Variables:   x = 10k     then use x;  'ans' is the last result
Conversion:  10m -> n    (or: 10m to n)
  targets:   a prefix letter, base (or 1), eng (default), sci
Commands:    help  vars  quit/exit",
        functions.join(" "),
        constants.join(" ")
    );
}
