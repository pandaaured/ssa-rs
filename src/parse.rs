//! We start with the following small grammar of LLVM IR:
//!
//! module     := function*
//! function   := "define" "void" GLOBAL "(" ")" "{" "ret" "void" "}"
//!
use std::collections::HashMap;

use crate::lex::{Identifier, TokenKind};

use crate::instructions::Instruction;
use crate::ssa::{BasicBlock, BlockID, Function, FunctionID, Module, Operand, Terminator, ValueID};
use crate::types::Type;

#[derive(Debug, thiserror::Error)]
#[error("expected {expected} at token {position}, found {found}")]
pub struct ParseError {
    /// The position at which an error was detected during the parsing process.
    pub position: usize,
    /// The expected string.
    pub expected: &'static str,
    /// The string that was found.
    pub found: String,
}

struct _FunctionContext {
    next_value: u32,
    next_block: u32,

    values: HashMap<Identifier, ValueID>,
    blocks: HashMap<Identifier, BlockID>,

    value_types: HashMap<ValueID, Type>,
    return_type: Type,
}

/// A parser consists of a slice of tokens with the same lifetime as the parser itself
/// along with a position indicator.
pub struct Parser<'a> {
    tokens: &'a [TokenKind],
    pos: usize,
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
    fn expect(
        &mut self,
        expected: &'static str,
        matches: impl FnOnce(&TokenKind) -> bool,
    ) -> Result<(), ParseError> {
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
            let index = u32::try_from(functions.len())
                .map_err(|_| self.error("fewer functions in module"))?;

            let function = self.parse_function(FunctionID(index))?;
            functions.push(function);
        }

        todo!();

        // Ok(Module { functions })
    }

    /// Parses functions. The current grammar of a function is as shown in the module-level comments:
    ///
    /// function :=
    ///     "define" type global_identifier
    ///     "(" parameters? ")"
    ///     "{" entry_block labeled_block* "}"
    ///
    /// parameters := parameter ("," parameter)*
    ///
    /// parameter := type local_identifier
    ///
    /// type := "void" | "i1" | "i8" | "i16" | "i32" | "i64"
    ///
    /// entry_block := (block_label ":")> instruction* terminator
    /// labeled_block := block_label ":" instruction* terminator
    ///
    /// instruction := local_identifier "=" binary_instruction
    ///
    /// binary_instruction :=
    ///     wrapping_opcode wrap_flags type operand "," operand
    ///   | exact_opcode "exact"? type operand "," operand
    ///   | plain_opcode type operand "," operand
    ///   | "or" "disjoint"? type operand "," operand
    ///
    ///                        
    /// wrapping_opcode := "add" | "sub" | "mul" | "shl"
    ///
    /// wrap_flags := ("nuw" "nsw"? | "nsw" "nuw"?)?
    ///
    /// exact_opcode := "udiv" | "sdiv" | "lshr" | "ashr"
    ///
    /// plain_opcode := "urem" | "srem" | "and"
    ///
    /// operand := local_identifier | integer_literal
    ///
    /// terminator := "ret", "void"
    ///             | "ret", integer_type, operand
    ///             | "br", "label" local_identifier
    ///             | "br", "i1", operand, ",", "label", local_identifier,
    ///                                    ",", "label", local_identifier
    ///             
    fn parse_function(&mut self, _id: FunctionID) -> Result<Function, ParseError> {
        self.expect("define", |x| matches!(x, TokenKind::Define))?;

        // Parameter list
        self.expect("(", |x| matches!(x, TokenKind::Lparen))?;
        self.expect(")", |x| matches!(x, TokenKind::Rparen))?;

        // Body
        self.expect("{", |x| matches!(x, TokenKind::Lbrace))?;
        //
        self.expect("}", |x| matches!(x, TokenKind::Rbrace))?;

        todo!()
    }

    fn _parse_basic_block(&mut self) -> Result<BasicBlock, ParseError> {
        todo!()
    }

    fn _parse_instruction(&mut self) -> Result<Instruction, ParseError> {
        todo!()
    }

    fn _parse_terminator(&mut self) -> Result<Terminator, ParseError> {
        todo!()
    }

    fn _parse_operand(&mut self, _ty: Type) -> Result<Operand, ParseError> {
        todo!()
    }
}
