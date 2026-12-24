//! HELPER FUNCTIONS FOR TEST FILES `tests/lex.rs` AND `tests/parse.rs`.

use ssa_rs::parse::{ParseError, Parser};
use ssa_rs::ssa::Module;

/// Read a test file to a string.
#[allow(dead_code)]
pub fn file_read(name: &str) -> String {
    std::fs::read_to_string(format!("tests/files/{name}"))
        .unwrap_or_else(|e| panic!("test file {name:?} should be readable: {e}"))
}

/// Read a test file to a string, then lex it. 
/// REQUIRES: The file lexes successfully!
#[allow(dead_code)]
pub fn parse_ir(src: &str) -> Result<Module, ParseError> {
    let tokens = ssa_rs::lex::Lexer::new(src)
        .lex()
        .expect("Success upon lexing is a precondition of this function.");
    Parser::new(&tokens).parse_module()
}
