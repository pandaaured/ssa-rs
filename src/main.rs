use std::path::PathBuf;
use std::process::ExitCode;

use ssa_rs::lex::Lexer;
use clap::Parser;


#[derive(Debug, thiserror::Error)]
enum InputError {
    #[error("failed to read{}: {source}", path.display())]
    Read {
        path: PathBuf, 
        #[source]
        source: std::io::Error,
    },

    #[error("failed to lex{}: {source}", path.display())]
    Lex {
        path: PathBuf,
        #[source]
        source: ssa_rs::lex::LexError,
    },
}


#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Input file
    path: PathBuf
}

/// Main program routine. If no error is propagated, sets the exit code to SUCCESS. Otherwise,
/// sets the exit code to FAILURE.
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
} 

fn run() -> Result<(), InputError> {
    let args = Args::parse();
    let path = args.path;

    // Stage 1: Read the file.
    let file = std::fs::read_to_string(&path)
        .map_err(|source| InputError::Read {
            path: path.clone(), source,
        })?;

    // Stage 2: Run the lexer.
    let lexer = Lexer::new(&file); 
    let tokenstream = lexer
        .lex()
        .map_err(|source| InputError::Lex {
            path: path.clone(), source,
        })?;

    Ok(())
}
