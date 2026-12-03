//! We start with the following small grammar of LLVM IR:
//! 
//! module     := function*
//! function   := "define" "void" GLOBAL "(" ")" "{" "ret" "void" "}"
//!


use crate::lex::{Identifier, TokenKind};

use crate::ssa::{Module, Function, BasicBlock, Terminator, Operand};
use crate::types::Type;
use crate::instructions::Instruction;


#[derive(Debug, thiserror::Error)]
#[error("expected {expected} at token {position}, found {found}")]
pub struct ParseError {
    /// The position at which an error was detected during the parsing process.
    pub position: usize,
    /// The expected string.
    pub expected: &'static str,
    /// The string that was found.
    pub found: String
}

/// A parser consists of a slice of tokens with the same lifetime as the parser itself
/// along with a position indicator.
pub struct Parser<'a> {
    tokens: &'a [TokenKind],
    pos: usize
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [TokenKind]) -> Self {
        Self { tokens, pos: 0 }
    }

    /// Peeks at the currently selected token, if any.
    fn peek(&self) -> Option<&'a TokenKind> {
        self.tokens.get(self.pos)
    }

    /// Creates a ParseError message from the current parser state and an expected parser state.
    fn error(&self, expected: &'static str) -> ParseError {
        ParseError {
            position: self.pos,
            expected,
            found: match self.peek() {
                Some(token) => format!("{token:?}"),
                None => "end of input".to_owned(),
            },
        }
    }

    /// Advances the parser by one and expects a certain token. Takes closure in as argument to
    /// describe the desired behavior of the matcher, expected string provided for error messages.
    fn expect(&mut self, expected: &'static str, matches: impl FnOnce(&TokenKind) -> bool) -> Result<(), ParseError> {
        match self.peek() {
            Some(token) if matches(token) => {
                self.pos += 1;
                Ok(())
            }
            _ => Err(self.error(expected)),
        }
    }

    /// The top-level function of the parser. Currently, we assume that our programs only use one
    /// module, so this is the entry point of our program into the parser. We create a module of
    /// parsed functions and return this as our fully parsed program representation.
    pub fn parse_module(&mut self) -> Result<Module, ParseError> { 
        let mut functions = Vec::new();

        while self.peek().is_some() {
            functions.push(self.parse_function()?);
        }

        Ok(Module { functions })
    }


    /// Parses functions. The current grammar of a function is as shown in the module-level comments:
    /// function   := "define" "void" GLOBAL "(" ")" "{" "ret" "void" "}"
    ///
    fn parse_function(&mut self) -> Result<Function, ParseError> { todo!() }

    fn parse_basic_block(&mut self) -> Result<BasicBlock, ParseError> { todo!() }

    fn parse_instruction(&mut self) -> Result<Instruction, ParseError> { todo!() }

    fn parse_terminator(&mut self) -> Result<Terminator, ParseError> { todo!() }

    fn parse_type(&mut self) -> Result<Type, ParseError> { todo!() }

    fn parse_operand(&mut self, ty: Type) -> Result<Operand, ParseError> { todo!() }
}
