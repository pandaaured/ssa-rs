//! Parse LLVM IR into ssa-rs' custom intermediate representation data structures.
//!
//! The parser is a hand-written recursive descent parser. We start by parsing the
//! highest-level structures and then recursively traverse the implied syntax tree.
//! The grammar is sadly not LL(1).
//!
//! Grammars for production rules are provided in EBNF. We use the following notation:
//! ```text
//! :=         denoting DEFINITION
//! |          denoting ALTERNATION
//! a b        denoting CONCATENATION
//! (...)      denoting GROUPING
//! a*         denoting KLEENE STAR
//! a?         denoting OPTIONALITY
//! snake_case denoting NONTERMINAL SYMBOLS
//! PascalCase denoting TERMINAL SYMBOLS
//! ```
//!
//! Note that this document will strive to include examples of terms that are representative
//! of production rules whenever possible (though, this is a work in progress.)
//!
//! Each function documents its relevant production rules, but we include all such rules at the
//! top of the document to serve as a useful reference for all rules in one location.
//!
//! ====--- BEGIN LLVM IR GRAMMAR ---====
//!
//! module := (declaration | function)*
//!
//! declaration := "declare" type global_identifier "(" decl_params? ")"
//! decl_params := int_type local_identifier? ("," int_type local_identifier?)*
//!
//! function := "define" type global_identifier "(" parameters? ")" "{" entry_block labeled_block* "}"
//!
//! parameters := parameter ("," parameter)*
//! parameter  := int_type local_identifier
//!
//! type := "void" | int_type
//!
//! int_type := "i1" | "i8" | "i16" | "i32" | "i64"
//!
//! global_identifier := Global(Identifier)
//!
//! local_identifier := Local(Identifier)
//!
//! block_label := LabelName | IntegerLiteral
//!
//! entry_block   := (block_label ":")? instruction* terminator
//! labeled_block := block_label ":" instruction* terminator
//!
//! wrap_flags := ("nuw" "nsw"? | "nsw" "nuw"?)?
//!
//! binary_rhs := int_type operand "," operand
//!
//! instruction := local_identifier "=" binary_instruction
//! binary_instruction :=
//!     wrapping_opcode wrap_flags int_type operand "," operand
//!   | exact_opcode "exact"? int_type operand "," operand
//!   | plain_opcode int_type operand "," operand
//!   | "or" "disjoint"? int_type operand "," operand
//!   | "icmp" "samesign"? cond int_type operand "," operand
//!
//! wrapping_opcode := "add" | "sub" | "mul" | "shl"
//! exact_opcode    := "udiv" | "sdiv" | "lshr" | "ashr"
//! plain_opcode    := "urem" | "srem" | "and"
//! cond            := "eq" | "ne" | "ugt" | "uge" | "ult" | "ule" | "sgt" | "sge" | "slt" | "sle"
//!
//! terminator := "ret" "void"
//!             | "ret" int_type operand
//!             | "br" "label" local_identifier
//!             | "br" "i1" operand "," "label" local_identifier
//!                                 "," "label" local_identifier
//!
//! operand := local_identifier | integer_literal
//!
//! ====--- END LLVM IR GRAMMAR ---====
//!
//! TODO: Convert from our intermediate representation to LLVM IR (serialize it). This
//! also has the benefit of being a more readable format.

use std::collections::{HashMap, HashSet};

use crate::instructions::{
    Add, And, Ashr, Cond, ICmp, Instruction, Lshr, Mul, Or, Sdiv, Shl, Srem, Sub, Udiv, Urem,
    WrapFlags, Xor,
};
use crate::lex::{Identifier, TokenKind};
use crate::ssa::{
    BasicBlock, BlockID, Function, FunctionDecl, FunctionID, Module, Operand, Terminator, ValueID,
};
use crate::types::Type;

/// The parser can fail in one of two ways: either there is an unexpected token in the parsing
/// stream, or the semantics of our IR conflict with a token that was found in the parsing
/// stream. The latter mode is somewhat less apparent, so we provide an example:
///
/// If while parsing an `.ll` file, we encounter two global symbols of the same name within the
/// same module, e.g. `@main`, this constitutes a semantic error, since LLVM IR explicitly forbids
/// this from happening.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum ParseError {
    #[error("at token {position}: expected {expected}, found {found}")]
    UnexpectedToken {
        /// The position of the errant token within the sequence of tokens being parsed,
        /// zero-indexed.
        position: usize,
        /// The expected token(s).
        expected: &'static str,
        /// The found token.
        found: String,
    },
    #[error("at token {position}: {message}")]
    Semantic {
        /// The position of the errant token within the sequence of tokens being parsed,
        /// zero-indexed.
        position: usize,
        /// Description of the semantic violation.
        message: String,
    },
}

/// The context of a function consists of its symbol table and an ID allocator which maps each
/// block to a unique BlockID and each register into a ValueID.
struct FunctionContext {
    /// The next ValueID index to be assigned to a subsequently parsed object which takes a ValueID.
    /// We initialize this counter at 0, assign IDs based on the state of the context, and then
    /// increment the context.
    next_value: u32,
    /// The next BlockID index to be assigned to a subsequently parsed block. We initialize this
    /// counter at 0, assign IDs based on the state of the context, and then increment the context.
    next_block: u32,
    /// A map between a local %name register to a ValueID.
    values: HashMap<Identifier, ValueID>,
    /// A map between a block's label name to a BlockID.
    blocks: HashMap<Identifier, BlockID>,
    /// The list of blocks that have already been parsed.
    defined_blocks: HashSet<BlockID>,

    block_ref_pos: HashMap<BlockID, usize>,
    /// The associated type with each ValueID.
    value_types: HashMap<ValueID, Type>,
    /// The corresponding Identifier for every ValueID.
    value_names: HashMap<ValueID, Identifier>,
    return_type: Type,
}

impl FunctionContext {
    fn new(return_type: Type) -> Self {
        Self {
            next_value: 0,
            next_block: 0,
            values: HashMap::new(),
            blocks: HashMap::new(),
            defined_blocks: HashSet::new(),
            block_ref_pos: HashMap::new(),
            value_types: HashMap::new(),
            value_names: HashMap::new(),
            return_type,
        }
    }

    /// If the identifier has an existing value associated with it, reject on semantic
    /// grounds (wrror propagates up to calling parse function.) Otherwise, assign it a new ValueID.
    fn define_value(&mut self, ident: Identifier, ty: Type) -> Result<ValueID, String> {
        if self.values.contains_key(&ident) {
            return Err(format!("duplicate local value {ident:?}"));
        }
        let id = ValueID(self.next_value);
        self.next_value += 1;
        self.values.insert(ident.clone(), id);
        self.value_types.insert(id, ty);
        self.value_names.insert(id, ident);
        Ok(id)
    }

    /// Allocate a block with no label. This is ideally used for an entry block that has no
    /// label associated with it.
    fn alloc_anon_block(&mut self) -> BlockID {
        let id = BlockID(self.next_block);
        self.next_block += 1;
        self.defined_blocks.insert(id);
        id
    }

    /// If the identifier has an existing block associated with it, return that BlockID. Otherwise,
    /// allocate and store a new one in blocks.
    fn get_or_reserve_block(&mut self, ident: Identifier, pos: Option<usize>) -> BlockID {
        let id = if let Some(&id) = self.blocks.get(&ident) {
            id
        } else {
            let id = BlockID(self.next_block);
            self.next_block += 1;
            self.blocks.insert(ident, id);
            id
        };
        if let Some(pos) = pos {
            self.block_ref_pos.entry(id).or_insert(pos);
        }
        id
    }

    /// Define a block internally with a given label. If the identifier you are requesting
    /// a block for has already been assigned, error.
    fn define_block(&mut self, ident: Identifier) -> Result<BlockID, ()> {
        let id = self.get_or_reserve_block(ident, None);
        if !self.defined_blocks.insert(id) {
            return Err(());
        }
        Ok(id)
    }
}

/// A parser consists of a slice of tokens with the same lifetime as the parser itself
/// along with a position indicator. Our current parser halts immediately upon reaching
/// an error state. This behavior may be changed in the future.
pub struct Parser<'a> {
    tokens: &'a [TokenKind],
    pos: usize,
}

impl<'a> Parser<'a> {
    /// Initialize a parser from a token stream by setting the position of the parser to the
    /// very first token.
    pub fn new(tokens: &'a [TokenKind]) -> Self {
        Self { tokens, pos: 0 }
    }

    /// Peeks at the currently selected token, if any.
    fn peek(&self) -> Option<&'a TokenKind> {
        self.tokens.get(self.pos)
    }

    /// Peeks at the token immediately following the current one, if any.
    fn peek_next(&self) -> Option<&'a TokenKind> {
        self.tokens.get(self.pos + 1)
    }

    /// Creates an unexpected-token `ParseError` at the current parser position.
    fn error(&self, expected: &'static str) -> ParseError {
        ParseError::UnexpectedToken {
            position: self.pos,
            expected,
            found: match self.peek() {
                Some(token) => format!("{token:?}"),
                None => "end of input".to_owned(),
            },
        }
    }

    /// Creates a semantic `ParseError` anchored at a previously captured token position.
    fn semantic_error(&self, position: usize, message: impl Into<String>) -> ParseError {
        ParseError::Semantic {
            position,
            message: message.into(),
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

    /// Parses a module into declarations and function definitions.
    ///
    /// ```text
    /// module := (declaration | function)*
    /// ```
    pub fn parse_module(&mut self) -> Result<Module, ParseError> {
        let mut declarations: Vec<FunctionDecl> = Vec::new();
        let mut functions: Vec<Function> = Vec::new();
        let mut read_globals: HashSet<Identifier> = HashSet::new();

        while let Some(tok) = self.peek() {
            let total = declarations.len() + functions.len();
            let id = FunctionID(u32::try_from(total).map_err(|_| {
                self.semantic_error(self.pos, "too many functions in module (exceeds u32::MAX)")
            })?);
            match tok {
                TokenKind::Declare => {
                    let decl_pos = self.pos;
                    let decl = self.parse_declaration(id)?;
                    if !read_globals.insert(decl.name.clone()) {
                        return Err(self.semantic_error(
                            decl_pos,
                            format!("duplicate global declaration {:?}", decl.name),
                        ));
                    }
                    declarations.push(decl);
                }
                TokenKind::Define => {
                    let func_pos = self.pos;
                    let func = self.parse_function(id)?;
                    if !read_globals.insert(func.name.clone()) {
                        return Err(self.semantic_error(
                            func_pos,
                            format!("duplicate global function {:?}", func.name),
                        ));
                    }
                    functions.push(func);
                }
                _ => return Err(self.error("'declare' or 'define'")),
            }
        }

        Ok(Module {
            declarations,
            functions,
        })
    }

    /// Parse a function declaration.
    ///
    /// ```text
    /// declaration := "declare" type global_identifier "(" decl_params? ")"
    /// decl_params := int_type local_identifier? ("," int_type local_identifier?)*
    /// ```
    fn parse_declaration(&mut self, id: FunctionID) -> Result<FunctionDecl, ParseError> {
        self.expect("'declare'", |x| matches!(x, TokenKind::Declare))?;

        let return_type = self.parse_type()?;
        let name = self.parse_global()?;

        self.expect("'('", |x| matches!(x, TokenKind::Lparen))?;
        let mut params = Vec::new();
        if !matches!(self.peek(), Some(TokenKind::Rparen)) {
            loop {
                params.push(self.parse_int_type()?);
                if matches!(self.peek(), Some(TokenKind::Local(_))) {
                    self.pos += 1;
                }
                if matches!(self.peek(), Some(TokenKind::Comma)) {
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }
        self.expect("')'", |x| matches!(x, TokenKind::Rparen))?;

        Ok(FunctionDecl {
            id,
            name,
            params,
            return_type,
        })
    }

    /// Parse a function definition.
    ///
    /// ```text
    /// function := "define" type global_identifier "(" parameters? ")" "{" entry_block labeled_block* "}"
    /// ```
    fn parse_function(&mut self, id: FunctionID) -> Result<Function, ParseError> {
        self.expect("'define'", |x| matches!(x, TokenKind::Define))?;

        let return_type = self.parse_type()?;
        let name = self.parse_global()?;
        let mut ctx = FunctionContext::new(return_type);

        // Parameter list
        self.expect("'('", |x| matches!(x, TokenKind::Lparen))?;
        let params = self.parse_parameters(&mut ctx)?;
        self.expect("')'", |x| matches!(x, TokenKind::Rparen))?;

        // Body --- parse basic blocks until '}'
        self.expect("'{'", |x| matches!(x, TokenKind::Lbrace))?;
        let entry = self.parse_basic_block(&mut ctx, true)?;
        let entry_id = entry.id;

        let mut blocks = vec![entry];
        while !matches!(self.peek(), Some(TokenKind::Rbrace) | None) {
            blocks.push(self.parse_basic_block(&mut ctx, false)?);
        }
        self.expect("'}'", |x| matches!(x, TokenKind::Rbrace))?;

        if let Some((missing, bid)) = ctx
            .blocks
            .iter()
            .find(|(_, bid)| !ctx.defined_blocks.contains(bid))
        {
            let pos = ctx.block_ref_pos.get(bid).copied().unwrap_or(self.pos);
            return Err(self.semantic_error(pos, format!("undefined branch target {missing:?}")));
        }

        Ok(Function {
            id,
            name,
            params,
            return_type: ctx.return_type,
            entry: entry_id,
            blocks,
            value_types: ctx.value_types,
            value_names: ctx.value_names,
        })
    }

    /// Parse function parameters. You can have 0 or more parameters, as shown below.
    /// ```llvm
    /// @foo() {}
    ///
    /// @bar(i32 %arg) {}
    ///
    /// @baz(i32 %arg1, i32 %arg2) {}
    /// ```
    ///
    /// ```text
    /// parameters := parameter ("," parameter)*
    /// parameter  := int_type local_identifier
    /// ```
    fn parse_parameters(&mut self, ctx: &mut FunctionContext) -> Result<Vec<ValueID>, ParseError> {
        let mut params = Vec::new();
        if matches!(self.peek(), Some(TokenKind::Rparen)) {
            return Ok(params);
        }

        loop {
            let ty = self.parse_int_type()?;
            let ident_pos = self.pos;
            let ident = self.parse_local()?;
            let id = ctx
                .define_value(ident, ty)
                .map_err(|msg| self.semantic_error(ident_pos, msg))?;
            params.push(id);

            if matches!(self.peek(), Some(TokenKind::Comma)) {
                self.pos += 1;
            } else {
                break;
            }
        }

        Ok(params)
    }

    /// Parse a return type. Currently, options are `void` or an integer type.
    ///
    /// ```text
    /// type := "void" | int_type
    /// ```
    fn parse_type(&mut self) -> Result<Type, ParseError> {
        let ty = match self.peek() {
            Some(TokenKind::Void) => Type::Void,
            Some(TokenKind::IntType(u32)) => Type::Int(*u32),
            _ => return Err(self.error("type")),
        };
        self.pos += 1;
        Ok(ty)
    }

    /// Parse an integer value/parameter type. The LLVM specification suggests that
    /// the number N in the string "iN" should satisfy the following invariant:
    /// 1 <= N && N <= 8388607, the latter of which is (1 << 23) - 1.
    ///
    /// ```text
    /// int_type := IntType
    /// ```
    fn parse_int_type(&mut self) -> Result<Type, ParseError> {
        let size = match self.peek() {
            Some(TokenKind::IntType(u32)) => *u32,
            _ => return Err(self.error("integer type")),
        };
        if !(1..=(1 << 23) - 1).contains(&size) {
            return Err(self.semantic_error(self.pos, 
                    format!("integer bid witth {size} must be in 1..=8338607")));
        }

        self.pos += 1;
        Ok(Type::Int(size))
    }

    /// Parse a condition code.
    ///
    /// ```text
    /// cond := "eq" | "ne" | "ugt" | "uge" | "ult" | "ule" | "sgt" | "sge" | "slt"
    ///       | "sle"
    /// ```
    fn parse_cond(&mut self) -> Result<Cond, ParseError> {
        let cond = match self.peek() {
            Some(TokenKind::Eq) => Cond::Eq,
            Some(TokenKind::Ne) => Cond::Ne,
            Some(TokenKind::UGT) => Cond::UGT,
            Some(TokenKind::UGE) => Cond::UGE,
            Some(TokenKind::ULT) => Cond::ULT,
            Some(TokenKind::ULE) => Cond::ULE,
            Some(TokenKind::SGT) => Cond::SGT,
            Some(TokenKind::SGE) => Cond::SGE,
            Some(TokenKind::SLT) => Cond::SLT,
            Some(TokenKind::SLE) => Cond::SLE,
            _ => return Err(self.error("condition code")),
        };
        self.pos += 1;
        Ok(cond)
    }

    /// Parse global identifier.
    /// Consumes global `@`-sigil. Like in `define @main`.
    ///
    /// ```text
    /// global_identifier := Global(Identifier)
    /// ```
    fn parse_global(&mut self) -> Result<Identifier, ParseError> {
        match self.peek() {
            Some(TokenKind::Global(ident)) => {
                let ident = ident.clone();
                self.pos += 1;
                Ok(ident)
            }
            _ => Err(self.error("global identifier")),
        }
    }

    /// Parse local identifier.
    /// Consumes local `%`-sigil. Like in `define @main(i1 %arg)`
    ///
    ///
    /// ```text
    /// local_identifier := Local(Identifier)
    /// ```
    fn parse_local(&mut self) -> Result<Identifier, ParseError> {
        match self.peek() {
            Some(TokenKind::Local(ident)) => {
                let ident = ident.clone();
                self.pos += 1;
                Ok(ident)
            }
            _ => Err(self.error("local identifier")),
        }
    }

    /// Consume basic block label name.
    ///
    /// ```text
    /// block_label := LabelName | IntegerLiteral
    /// ```
    fn parse_block_label(&mut self) -> Result<(Identifier, String), ParseError> {
        let label_pos = self.pos;
        match self.peek() {
            Some(TokenKind::LabelName(name)) => {
                let name = name.clone();
                self.pos += 1;
                Ok((Identifier::Named(name.clone()), name))
            }
            Some(TokenKind::IntegerLiteral(raw)) => {
                let number = raw.parse::<u64>().map_err(|_| {
                    self.semantic_error(
                        label_pos,
                        format!("block label {raw:?} must be an unsigned integer"),
                    )
                })?;
                let raw = raw.clone();
                self.pos += 1;
                Ok((Identifier::Numbered(number), raw))
            }
            _ => Err(self.error("basic block label")),
        }
    }

    /// Parse one basic block. `is_entry` allows the label to be omitted.
    ///
    /// ```text
    /// entry_block   := (block_label ":")? instruction* terminator
    /// labeled_block := block_label ":" instruction* terminator
    /// ```
    fn parse_basic_block(
        &mut self,
        ctx: &mut FunctionContext,
        is_entry: bool,
    ) -> Result<BasicBlock, ParseError> {
        let has_label = matches!(
            (self.peek(), self.peek_next()),
            (
                Some(TokenKind::LabelName(_) | TokenKind::IntegerLiteral(_)),
                Some(TokenKind::Colon)
            )
        );

        let (id, name) = if has_label {
            let label_pos = self.pos;
            let (ident, raw) = self.parse_block_label()?;
            self.expect("':'", |t| matches!(t, TokenKind::Colon))?;
            let id = ctx.define_block(ident).map_err(|_| {
                self.semantic_error(label_pos, format!("duplicate basic block label {raw:?}"))
            })?;
            (id, Some(raw))
        } else if is_entry {
            (ctx.alloc_anon_block(), None)
        } else {
            return Err(self.error("basic block label"));
        };

        let mut instructions = Vec::new();
        while !matches!(self.peek(), Some(TokenKind::Ret | TokenKind::Br)) {
            if matches!(self.peek(), Some(TokenKind::Rbrace) | None) {
                return Err(self.error("'ret' or 'br'"));
            }
            instructions.push(self.parse_instruction(ctx)?);
        }

        let terminator = self.parse_terminator(ctx)?;
        Ok(BasicBlock {
            id,
            name,
            phis: Vec::new(),
            instructions,
            terminator,
        })
    }

    /// Parse `nuw` and `nsw` keywords, meaning "no unsigned wrap" and "no signed wrap"
    /// respectively. They can occur in either order.
    ///
    /// ```text
    /// wrap_flags := ("nuw" "nsw"? | "nsw" "nuw"?)?
    /// ```
    fn parse_wrap_flags(&mut self) -> WrapFlags {
        let mut nuw = false;
        let mut nsw = false;
        match self.peek() {
            Some(TokenKind::Nuw) => {
                nuw = true;
                self.pos += 1;
                if matches!(self.peek(), Some(TokenKind::Nsw)) {
                    nsw = true;
                    self.pos += 1;
                }
            }
            Some(TokenKind::Nsw) => {
                nsw = true;
                self.pos += 1;
                if matches!(self.peek(), Some(TokenKind::Nuw)) {
                    nuw = true;
                    self.pos += 1;
                }
            }
            _ => {}
        }
        WrapFlags { nuw, nsw }
    }

    /// Consume an optional modifier token. Currently, only `exact` or `disjoint`.
    fn consume_if(&mut self, matches: impl FnOnce(&TokenKind) -> bool) -> bool {
        if matches!(self.peek(), Some(tok) if matches(tok)) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    /// Parse the common `int_type operand "," operand` tail and bind the destination SSA value.
    ///
    /// ```text
    /// binary_rhs := int_type operand "," operand
    /// ```
    fn finish_binary_op(
        &mut self,
        ctx: &mut FunctionContext,
        dest_ident: Identifier,
        dest_pos: usize,
    ) -> Result<(Operand, Operand, ValueID, Type), ParseError> {
        let ty = self.parse_int_type()?;
        let lhs = self.parse_operand(ctx, ty)?;
        self.expect("','", |t| matches!(t, TokenKind::Comma))?;
        let rhs = self.parse_operand(ctx, ty)?;
        let dest = ctx
            .define_value(dest_ident, ty)
            .map_err(|msg| self.semantic_error(dest_pos, msg))?;
        Ok((lhs, rhs, dest, ty))
    }

    fn finish_icmp(
        &mut self,
        ctx: &mut FunctionContext,
        dest_ident: Identifier,
        dest_pos: usize,
    ) -> Result<(Cond, Operand, Operand, ValueID, Type), ParseError> {
        let cond = self.parse_cond()?;
        let ty = self.parse_int_type()?;
        let lhs = self.parse_operand(ctx, ty)?;
        self.expect("','", |t| matches!(t, TokenKind::Comma))?;
        let rhs = self.parse_operand(ctx, ty)?;
        let dest = ctx
            .define_value(dest_ident, Type::Int(1))
            .map_err(|msg| self.semantic_error(dest_pos, msg))?;
        Ok((cond, lhs, rhs, dest, ty))
    }

    /// Parse a single SSA binary instruction.
    ///
    /// ```text
    /// instruction := local_identifier "=" binary_instruction
    ///
    /// binary_instruction :=
    ///     wrapping_opcode wrap_flags int_type operand "," operand
    ///   | exact_opcode "exact"? int_type operand "," operand
    ///   | plain_opcode int_type operand "," operand
    ///   | "or" "disjoint"? int_type operand "," operand
    ///   | "icmp" "samesign"? cond int_type operand "," operand
    ///
    /// wrapping_opcode := "add" | "sub" | "mul" | "shl"
    /// exact_opcode    := "udiv" | "sdiv" | "lshr" | "ashr"
    /// plain_opcode    := "urem" | "srem" | "and"
    /// cond            := "eq" | "ne" | "ugt" | "uge" | "ult" | "ule" | "sgt" | "sge" | "slt"
    ///                  | "sle"
    /// ```
    fn parse_instruction(&mut self, ctx: &mut FunctionContext) -> Result<Instruction, ParseError> {
        let dest_pos = self.pos;
        let dest_ident = self.parse_local()?;
        self.expect("'='", |t| matches!(t, TokenKind::Equal))?;

        let opcode = self
            .peek()
            .ok_or_else(|| self.error("instruction opcode"))?;

        // Opcodes are grouped by category.
        match opcode {
            // These tokens correspond to wrapping instructions.
            TokenKind::Add | TokenKind::Sub | TokenKind::Mul | TokenKind::Shl => {
                let op = opcode;
                self.pos += 1;
                let flags = self.parse_wrap_flags();
                let (lhs, rhs, dest, ty) = self.finish_binary_op(ctx, dest_ident, dest_pos)?;
                Ok(match op {
                    TokenKind::Add => Instruction::Add(Add::add(lhs, rhs, dest, ty, flags)),
                    TokenKind::Sub => Instruction::Sub(Sub::sub(lhs, rhs, dest, ty, flags)),
                    TokenKind::Mul => Instruction::Mul(Mul::mul(lhs, rhs, dest, ty, flags)),
                    TokenKind::Shl => Instruction::Shl(Shl::shl(lhs, rhs, dest, ty, flags)),
                    _ => unreachable!(),
                })
            }
            // These tokens correspond to instructions that check whether the result of the
            // operation is exact. If not, then they poison the value. TODO: Make poison in the
            // future, maybe
            TokenKind::Udiv | TokenKind::Sdiv | TokenKind::Lshr | TokenKind::Ashr => {
                let op = opcode;
                self.pos += 1;
                let exact = self.consume_if(|t| matches!(t, TokenKind::Exact));
                let (lhs, rhs, dest, ty) = self.finish_binary_op(ctx, dest_ident, dest_pos)?;
                Ok(match op {
                    TokenKind::Udiv => Instruction::Udiv(Udiv::udiv(lhs, rhs, dest, ty, exact)),
                    TokenKind::Sdiv => Instruction::Sdiv(Sdiv::sdiv(lhs, rhs, dest, ty, exact)),
                    TokenKind::Lshr => Instruction::Lshr(Lshr::lshr(lhs, rhs, dest, ty, exact)),
                    TokenKind::Ashr => Instruction::Ashr(Ashr::ashr(lhs, rhs, dest, ty, exact)),
                    _ => unreachable!(),
                })
            }
            // No funny business here.
            TokenKind::Urem | TokenKind::Srem | TokenKind::And | TokenKind::Xor => {
                let op = opcode;
                self.pos += 1;
                let (lhs, rhs, dest, ty) = self.finish_binary_op(ctx, dest_ident, dest_pos)?;
                Ok(match op {
                    TokenKind::Urem => Instruction::Urem(Urem::urem(lhs, rhs, dest, ty)),
                    TokenKind::Srem => Instruction::Srem(Srem::srem(lhs, rhs, dest, ty)),
                    TokenKind::And => Instruction::And(And::and(lhs, rhs, dest, ty)),
                    TokenKind::Xor => Instruction::Xor(Xor::xor(lhs, rhs, dest, ty)),
                    _ => unreachable!(),
                })
            }
            // If `disjoint` is set, optimizer thinks that `lhs & rhs == 0`. If this is not the case,
            // then poison. TODO: Poison the well.
            TokenKind::Or => {
                self.pos += 1;
                let disjoint = self.consume_if(|t| matches!(t, TokenKind::Disjoint));
                let (lhs, rhs, dest, ty) = self.finish_binary_op(ctx, dest_ident, dest_pos)?;
                Ok(Instruction::Or(Or::or(lhs, rhs, dest, ty, disjoint)))
            }
            TokenKind::ICmp => {
                self.pos += 1;
                let samesign = self.consume_if(|t| matches!(t, TokenKind::SameSign));
                let (cond, lhs, rhs, dest, ty) = self.finish_icmp(ctx, dest_ident, dest_pos)?;
                Ok(Instruction::ICmp(ICmp::icmp(
                    lhs, rhs, dest, ty, cond, samesign,
                )))
            }
            _ => Err(self.error("instruction opcode")),
        }
    }

    /// Parse a basic-block terminator. Currently, only `ret` or `br`.
    ///
    /// ```text
    /// terminator := "ret" "void"
    ///             | "ret" int_type operand
    ///             | "br" "label" local_identifier
    ///             | "br" "i1" operand "," "label" local_identifier
    ///                                 "," "label" local_identifier
    /// ```
    fn parse_terminator(&mut self, ctx: &mut FunctionContext) -> Result<Terminator, ParseError> {
        match self.peek() {
            Some(TokenKind::Ret) => {
                self.pos += 1;
                let ty_pos = self.pos;
                let ty = self.parse_type()?;
                if ty != ctx.return_type {
                    return Err(self.semantic_error(
                        ty_pos,
                        format!(
                            "return type {ty:?} does not match function return type {:?}",
                            ctx.return_type
                        ),
                    ));
                }
                match ty {
                    Type::Void => Ok(Terminator::Return(None)),
                    _ => Ok(Terminator::Return(Some(self.parse_operand(ctx, ty)?))),
                }
            }
            Some(TokenKind::Br) => {
                self.pos += 1;
                match self.peek() {
                    Some(TokenKind::Label) => {
                        self.pos += 1;
                        let target_pos = self.pos;
                        let target = self.parse_local()?;
                        Ok(Terminator::Branch(
                            ctx.get_or_reserve_block(target, Some(target_pos)),
                        ))
                    }
                    Some(TokenKind::IntType(1)) => {
                        self.pos += 1;
                        let condition = self.parse_operand(ctx, Type::Int(1))?;
                        self.expect("','", |t| matches!(t, TokenKind::Comma))?;
                        self.expect("'label'", |t| matches!(t, TokenKind::Label))?;
                        let then_pos = self.pos;
                        let then_block =
                            ctx.get_or_reserve_block(self.parse_local()?, Some(then_pos));
                        self.expect("','", |t| matches!(t, TokenKind::Comma))?;
                        self.expect("'label'", |t| matches!(t, TokenKind::Label))?;
                        let else_pos = self.pos;
                        let else_block =
                            ctx.get_or_reserve_block(self.parse_local()?, Some(else_pos));
                        Ok(Terminator::ConditionalBranch {
                            condition,
                            then_block,
                            else_block,
                        })
                    }
                    _ => Err(self.error("'label' or 'i1'")),
                }
            }
            _ => Err(self.error("'ret' or 'br'")),
        }
    }

    /// Parse a value reference or integer constant operand of the expected `Type`.
    ///
    /// ```text
    /// operand := local_identifier | integer_literal
    /// ```
    fn parse_operand(&mut self, ctx: &FunctionContext, ty: Type) -> Result<Operand, ParseError> {
        let op_pos = self.pos;
        match self.peek() {
            Some(TokenKind::Local(ident)) => {
                let id = *ctx.values.get(ident).ok_or_else(|| {
                    self.semantic_error(op_pos, format!("undefined local value {ident:?}"))
                })?;
                if let Some(&actual_ty) = ctx.value_types.get(&id)
                    && actual_ty != ty
                {
                    return Err(self.semantic_error(
                        op_pos,
                        format!("operand type {actual_ty:?} does not match expected type {ty:?}"),
                    ));
                }
                self.pos += 1;
                Ok(Operand::Value(id))
            }
            Some(TokenKind::IntegerLiteral(raw)) => {
                let value = raw.parse::<i64>().map_err(|_| {
                    self.semantic_error(
                        op_pos,
                        format!("integer literal {raw:?} does not fit in i64"),
                    )
                })?;
                self.pos += 1;
                Ok(Operand::Constant { ty, value })
            }
            _ => Err(self.error("local identifier or integer literal")),
        }
    }
}
