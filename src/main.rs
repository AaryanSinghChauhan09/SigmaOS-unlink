#![forbid(unsafe_code)]
use sigmaos_unlink::unlink;
use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "--version") {
        println!("Usage: unlink FILE\n\nRemove the given FILE. Unlike rm, unlink refuses directories.\n\n      --help        display this help and exit\n      --version     output version information and exit");
        return ExitCode::SUCCESS;
    }
    if args.len() != 1 {
        eprintln!("unlink: missing operand");
        eprintln!("Try 'unlink --help' for more information.");
        return ExitCode::from(1);
    }
    match unlink(&args[0]) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(io::stderr(), "unlink: cannot unlink '{}': {}", args[0], e);
            ExitCode::from(1)
        }
    }
}
