//! Parse LLVM IR into ssa-rs' custom intermediate representation data structures.
//!
//! The parser is a hand-written recursive descent parser. We start by parsing the
//! highest-level structures and then recursively traverse the implied syntax tree.
//! The grammar is sadly not LL(1). This parser is single pass, so the position
//! in the token stream monotonically increases.
//!
//! TODO: Add description of the backward checking.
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
//! "..."      denoting LITERAL TOKEN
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
//! decl_params := value_type local_identifier? ("," value_type local_identifier?)*
//!
//! function := "define" type global_identifier "(" parameters? ")" "{" entry_block labeled_block* "}"
//!
//! parameters := parameter ("," parameter)*
//! parameter  := value_type local_identifier
//!
//! type := "void" | value_type
//! value_type := int_type | "ptr"
//! int_type := IntType
//!
//! global_identifier := Global
//!
//! local_identifier := Local
//!
//! block_label := LabelName | IntegerLiteral
//!
//! entry_block   := (block_label ":")? instruction* terminator
//! labeled_block := block_label ":" phi* instruction* terminator
//!
//! phi          := local_identifier "=" "phi" value_type phi_incoming ("," phi_incoming)*
//! phi_incoming := "[" operand "," local_identifier "]"
//!
//! wrap_flags := ("nuw" "nsw"? | "nsw" "nuw"?)?
//!
//! binary_rhs := int_type operand "," operand
//!
//! instruction := store_instruction
//!              | call_instruction
//!              | local_identifier "=" (binary_instruction | load_instruction | call_instruction)
//!
//! load_instruction  := "load" "volatile"? value_type "," "ptr" operand ("," "align" IntegerLiteral)?
//! store_instruction := "store" "volatile"? value_type operand "," "ptr" operand ("," "align" IntegerLiteral)?
//! call_instruction  := "call" type global_identifier "(" call_args? ")"
//! call_args         := call_arg ("," call_arg)*
//! call_arg          := value_type operand
//!
//! binary_instruction :=
//!     wrapping_opcode wrap_flags binary_rhs
//!   | exact_opcode "exact"? binary_rhs
//!   | plain_opcode binary_rhs
//!   | "or" "disjoint"? binary_rhs
//!   | "icmp" "samesign"? cond binary_rhs
//!
//! wrapping_opcode := "add" | "sub" | "mul" | "shl"
//! exact_opcode    := "udiv" | "sdiv" | "lshr" | "ashr"
//! plain_opcode    := "urem" | "srem" | "and" | "xor"
//! cond            := "eq" | "ne" | "ugt" | "uge" | "ult" | "ule" | "sgt" | "sge" | "slt" | "sle"
//!
//! terminator := "ret" "void"
//!             | "ret" value_type operand
//!             | "br" "label" local_identifier
//!             | "br" "i1" operand "," "label" local_identifier
//!                                 "," "label" local_identifier
//!
//! operand := local_identifier | IntegerLiteral
//!
//! ====--- END LLVM IR GRAMMAR ---====
//!
//! TODO: Convert from our intermediate representation to LLVM IR (serialize it). This
//! also has the benefit of being a more readable format.

use std::collections::{HashMap, HashSet};

use crate::instructions::{
    Add, And, Ashr, Call, Cond, ICmp, Instruction, Load, Lshr, Mul, Or, Phi, Sdiv, Shl, Srem,
    Store, Sub, Udiv, Urem, WrapFlags, Xor,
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

/// Call sites that are linked to by instructions but which have not yet been parsed.
/// LLVM IR allows for calls to functions defined in the future and our parser is single pass,
/// so we must check for pending function calls.
struct PendingCall {
    /// What is the FunctionID of the function where the pending call was made?
    callee_id: FunctionID,
    /// The Identifier associated with the `callee_id`
    callee_name: Identifier,
    /// What is the return type of the pending function call?
    ret_ty: Type,
    /// What are the types of the arguments to the pending function call?
    arg_tys: Vec<Type>,
    /// The position of the callee to the pending function call.
    pos: usize,
}

/// The context of a module consists of its *global* symbol table and an ID allocator which maps
/// each function declaration or definition to a unique FunctionID, supporting forward references
/// and signature validation for calls.
struct ModuleContext {
    /// The next FunctionID index to be assigned to a subsequently parsed function or declaration.
    /// We initialize this counter at 0, assign IDs based on the state of the context, and then
    /// increment the counter.
    next_func: u32,
    /// A map between a global @name identifier and a FunctionID.
    globals: HashMap<Identifier, FunctionID>,
    /// The set of global identifiers that have already been declared or defined.
    defined_globals: HashSet<Identifier>,
    /// The associated parameter types and return type for each defined FunctionID.
    signatures: HashMap<FunctionID, (Vec<Type>, Type)>,
    /// Deferred call sites to validate once all declarations and definitions in the module are parsed.
    pending_calls: Vec<PendingCall>,
}

impl ModuleContext {
    fn new() -> Self {
        Self {
            next_func: 0,
            globals: HashMap::new(),
            defined_globals: HashSet::new(),
            signatures: HashMap::new(),
            pending_calls: Vec::new(),
        }
    }

    /// If the identifier has an existing function associated with it, return that FunctionID.
    /// Otherwise, allocate and store a new one in globals.
    fn get_or_reserve_function(&mut self, ident: Identifier) -> Result<FunctionID, &'static str> {
        if let Some(&id) = self.globals.get(&ident) {
            return Ok(id);
        }
        let id = FunctionID(self.next_func);
        self.next_func = self
            .next_func
            .checked_add(1)
            .ok_or("too many functions in module (exceeds u32::MAX)")?;
        self.globals.insert(ident, id);
        Ok(id)
    }

    /// If the identifier has already been declared or defined, reject on semantic grounds (error
    /// propagates up to calling parse function). Otherwise, assign it a FunctionID and record its
    /// signature.
    fn define_function(
        &mut self,
        ident: Identifier,
        params: Vec<Type>,
        return_type: Type,
        kind: &str,
    ) -> Result<FunctionID, String> {
        if !self.defined_globals.insert(ident.clone()) {
            return Err(format!("duplicate global {kind} {ident:?}"));
        }
        let id = self.get_or_reserve_function(ident)?;
        self.signatures.insert(id, (params, return_type));
        Ok(id)
    }
}

/// We create phi nodes at the beginning of basic blocks. However, they may have operands
/// whose value has not yet resolved. Therefore we must create a pending phi value.
///
/// Consider the following:
/// ```ll
/// define i32 @sum(i32 %n) {                       ; %n maps to ValueID(0)
/// entry:                                          ; BlockID(0)
///   br label %loop                                ; %loop maps to BlockID(1)
/// 
/// loop:
///   %i = phi i32 [ 0, %entry ], [ %next, %loop ]  ; %next maps to ValueID(2)
///   %next = add i32 %i, 1
///   %done = icmp eq i32 %next, %n
///   br i1 %done, label %exit, label %loop
///
/// exit:
///   ret i32 %next
/// }
/// ```
///
/// By the step we arrive at `[ %next, %loop ]`, we have yet to parse the identifier %next.
/// Therefore we create a pending value with the hope that it will resolve to a proper phi
/// node as we continue the parsing process.
///
struct PendingPhiValue {
    /// The block in which the pending phi value is found.
    block_idx: usize,
    /// The index of the pending phi value in the vector of pending phi values.
    phi_idx: usize,
    /// The index into a phi_incoming's pairs of (Operand, BlockID).
    incoming_idx: usize,
    ident: Identifier,
    expected_ty: Type,
    pos: usize,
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
    /// The set of pending phi values.
    pending_phi_values: Vec<PendingPhiValue>,
    /// The return type of the function.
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
            pending_phi_values: Vec::new(),
            return_type,
        }
    }

    /// If the identifier has an existing value associated with it, reject on semantic
    /// grounds (error propagates up to calling parse function.) Otherwise, assign it a new ValueID.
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
        let mut mod_ctx = ModuleContext::new();

        while let Some(tok) = self.peek() {
            match tok {
                TokenKind::Declare => {
                    let decl_pos = self.pos;
                    declarations.push(self.parse_declaration(&mut mod_ctx, decl_pos)?);
                }
                TokenKind::Define => {
                    let func_pos = self.pos;
                    functions.push(self.parse_function(&mut mod_ctx, func_pos)?);
                }
                _ => return Err(self.error("'declare' or 'define'")),
            }
        }

        for call in mod_ctx.pending_calls {
            if !mod_ctx.defined_globals.contains(&call.callee_name) {
                return Err(self.semantic_error(
                    call.pos,
                    format!("undefined function {:?}", call.callee_name),
                ));
            }
            let (expected_params, expected_ret) = &mod_ctx.signatures[&call.callee_id];
            if call.ret_ty != *expected_ret {
                return Err(self.semantic_error(
                    call.pos,
                    format!(
                        "call return type {:?} does not match signature return type {:?}",
                        call.ret_ty, expected_ret
                    ),
                ));
            }
            if call.arg_tys != *expected_params {
                return Err(self.semantic_error(
                    call.pos,
                    format!(
                        "call arguments {:?} do not match signature parameters {:?}",
                        call.arg_tys, expected_params
                    ),
                ));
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
    /// decl_params := value_type local_identifier? ("," value_type local_identifier?)*
    /// ```
    fn parse_declaration(
        &mut self,
        mod_ctx: &mut ModuleContext,
        decl_pos: usize,
    ) -> Result<FunctionDecl, ParseError> {
        self.expect("'declare'", |x| matches!(x, TokenKind::Declare))?;

        let return_type = self.parse_type()?;
        let name = self.parse_global()?;

        self.expect("'('", |x| matches!(x, TokenKind::Lparen))?;
        let mut params = Vec::new();
        if !matches!(self.peek(), Some(TokenKind::Rparen)) {
            loop {
                params.push(self.parse_value_type()?);
                self.consume_if(|x| matches!(x, TokenKind::Local(_)));
                if !self.consume_if(|x| matches!(x, TokenKind::Comma)) {
                    break;
                }
            }
        }
        self.expect("')'", |x| matches!(x, TokenKind::Rparen))?;

        let id = mod_ctx
            .define_function(name.clone(), params.clone(), return_type, "declaration")
            .map_err(|msg| self.semantic_error(decl_pos, msg))?;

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
    fn parse_function(
        &mut self,
        mod_ctx: &mut ModuleContext,
        func_pos: usize,
    ) -> Result<Function, ParseError> {
        self.expect("'define'", |x| matches!(x, TokenKind::Define))?;

        let return_type = self.parse_type()?;
        let name = self.parse_global()?;
        let mut ctx = FunctionContext::new(return_type);

        // Parameter list
        self.expect("'('", |x| matches!(x, TokenKind::Lparen))?;
        let params = self.parse_parameters(&mut ctx)?;
        self.expect("')'", |x| matches!(x, TokenKind::Rparen))?;

        let param_tys = params.iter().map(|vid| ctx.value_types[vid]).collect();
        let id = mod_ctx
            .define_function(name.clone(), param_tys, return_type, "function")
            .map_err(|msg| self.semantic_error(func_pos, msg))?;

        // Body --- parse basic blocks until '}'
        self.expect("'{'", |x| matches!(x, TokenKind::Lbrace))?;
        let entry = self.parse_basic_block(mod_ctx, &mut ctx, true, 0)?;
        let entry_id = entry.id;

        let mut blocks = vec![entry];
        while !matches!(self.peek(), Some(TokenKind::Rbrace) | None) {
            let idx = blocks.len();
            blocks.push(self.parse_basic_block(mod_ctx, &mut ctx, false, idx)?);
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

        for pending in ctx.pending_phi_values {
            let vid = *ctx.values.get(&pending.ident).ok_or_else(|| {
                self.semantic_error(
                    pending.pos,
                    format!("undefined local value {:?}", pending.ident),
                )
            })?;
            let actual_ty = ctx.value_types[&vid];
            if actual_ty != pending.expected_ty {
                return Err(self.semantic_error(
                    pending.pos,
                    format!(
                        "operand type {actual_ty:?} does not match expected type {:?}",
                        pending.expected_ty
                    ),
                ));
            }
            if let Instruction::Phi(phi) = &mut blocks[pending.block_idx].phis[pending.phi_idx] {
                phi.incoming[pending.incoming_idx].0 = Operand::Value(vid);
            }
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
    /// parameter  := value_type local_identifier
    /// ```
    fn parse_parameters(&mut self, ctx: &mut FunctionContext) -> Result<Vec<ValueID>, ParseError> {
        let mut params = Vec::new();
        if matches!(self.peek(), Some(TokenKind::Rparen)) {
            return Ok(params);
        }

        loop {
            let ty = self.parse_value_type()?;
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

    /// Parse a return type. Currently, options are `void`, an integer type, or a pointer type.
    ///
    /// ```text
    /// type := "void" | value_type
    /// ```
    fn parse_type(&mut self) -> Result<Type, ParseError> {
        match self.peek() {
            Some(TokenKind::Void) => {
                self.pos += 1;
                Ok(Type::Void)
            }
            Some(TokenKind::IntType(_) | TokenKind::Ptr) => self.parse_value_type(),
            _ => Err(self.error("type")),
        }
    }

    /// Parse a non-void value/parameter type.
    ///
    /// ```text
    /// value_type := int_type | "ptr"
    /// ```
    fn parse_value_type(&mut self) -> Result<Type, ParseError> {
        match self.peek() {
            Some(TokenKind::IntType(_)) => self.parse_int_type(),
            Some(TokenKind::Ptr) => {
                self.pos += 1;
                Ok(Type::Ptr { addrspace: 0 })
            }
            _ => Err(self.error("value type")),
        }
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
            Some(TokenKind::IntType(bits)) => *bits,
            _ => return Err(self.error("integer type")),
        };
        if !(1..=(1 << 23) - 1).contains(&size) {
            return Err(self.semantic_error(
                self.pos,
                format!("integer bit width {size} must be in 1..=8388607"),
            ));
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
    /// global_identifier := Global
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
    /// local_identifier := Local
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
    /// labeled_block := block_label ":" phi* instruction* terminator
    /// ```
    fn parse_basic_block(
        &mut self,
        mod_ctx: &mut ModuleContext,
        ctx: &mut FunctionContext,
        is_entry: bool,
        block_idx: usize,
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

        let mut phis = Vec::new();
        while matches!(
            (self.peek(), self.peek_next(), self.tokens.get(self.pos + 2)),
            (
                Some(TokenKind::Local(_)),
                Some(TokenKind::Equal),
                Some(TokenKind::Phi),
            )
        ) {
            if is_entry {
                return Err(self.semantic_error(
                    self.pos + 2,
                    "phi instructions are not allowed in the entry block",
                ));
            }
            phis.push(self.parse_phi(ctx, block_idx, phis.len())?);
        }

        let mut instructions = Vec::new();
        while !matches!(self.peek(), Some(TokenKind::Ret | TokenKind::Br)) {
            if matches!(self.peek(), Some(TokenKind::Rbrace) | None) {
                return Err(self.error("'ret' or 'br'"));
            }
            instructions.push(self.parse_instruction(mod_ctx, ctx)?);
        }

        let terminator = self.parse_terminator(ctx)?;
        Ok(BasicBlock {
            id,
            name,
            phis,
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

    /// Parse a phi instruction at the head of a labeled basic block.
    ///
    /// ```text
    /// phi          := local_identifier "=" "phi" value_type phi_incoming ("," phi_incoming)*
    /// phi_incoming := "[" operand "," local_identifier "]"
    /// ```
    fn parse_phi(
        &mut self,
        ctx: &mut FunctionContext,
        block_idx: usize,
        phi_idx: usize,
    ) -> Result<Instruction, ParseError> {
        let dest_pos = self.pos;
        let dest_ident = self.parse_local()?;
        self.expect("'='", |t| matches!(t, TokenKind::Equal))?;
        self.expect("'phi'", |t| matches!(t, TokenKind::Phi))?;
        let ty = self.parse_value_type()?;
        let dest = ctx
            .define_value(dest_ident, ty)
            .map_err(|msg| self.semantic_error(dest_pos, msg))?;

        let mut incoming = Vec::new();
        loop {
            self.expect("'['", |t| matches!(t, TokenKind::Lsqr))?;
            let val_pos = self.pos;
            let val = match self.peek() {
                Some(TokenKind::Local(ident)) if !ctx.values.contains_key(ident) => {
                    ctx.pending_phi_values.push(PendingPhiValue {
                        block_idx,
                        phi_idx,
                        incoming_idx: incoming.len(),
                        ident: ident.clone(),
                        expected_ty: ty,
                        pos: val_pos,
                    });
                    self.pos += 1;
                    Operand::Value(ValueID(0))
                }
                _ => self.parse_operand(ctx, ty)?,
            };
            self.expect("','", |t| matches!(t, TokenKind::Comma))?;
            let label_pos = self.pos;
            let label = self.parse_local()?;
            self.expect("']'", |t| matches!(t, TokenKind::Rsqr))?;
            let pred = ctx.get_or_reserve_block(label, Some(label_pos));
            incoming.push((val, pred));

            if !self.consume_if(|t| matches!(t, TokenKind::Comma)) {
                break;
            }
        }

        Ok(Instruction::Phi(Phi::phi(dest, ty, incoming)))
    }

    fn parse_optional_align(&mut self) -> Result<Option<u64>, ParseError> {
        if !self.consume_if(|t| matches!(t, TokenKind::Comma)) {
            return Ok(None);
        }
        self.expect("'align'", |t| matches!(t, TokenKind::Align))?;
        let align_pos = self.pos;
        let align = match self.peek() {
            Some(TokenKind::IntegerLiteral(raw)) => raw.parse::<u64>().map_err(|_| {
                self.semantic_error(
                    align_pos,
                    format!("alignment {raw:?} must be an unsigned integer"),
                )
            })?,
            _ => return Err(self.error("alignment integer literal")),
        };
        self.pos += 1;
        Ok(Some(align))
    }

    /// Parse a `load` instruction.
    ///
    /// ```text
    /// load_instruction := "load" "volatile"? value_type "," "ptr" operand ("," "align" IntegerLiteral)?
    /// ```
    fn parse_load(
        &mut self,
        ctx: &mut FunctionContext,
        dest_ident: Identifier,
        dest_pos: usize,
    ) -> Result<Instruction, ParseError> {
        self.expect("'load'", |t| matches!(t, TokenKind::Load))?;
        let volatile = self.consume_if(|t| matches!(t, TokenKind::Volatile));
        let ty = self.parse_value_type()?;
        self.expect("','", |t| matches!(t, TokenKind::Comma))?;
        self.expect("'ptr'", |t| matches!(t, TokenKind::Ptr))?;
        let ptr = self.parse_operand(ctx, Type::Ptr { addrspace: 0 })?;
        let align = self.parse_optional_align()?;
        let dest = ctx
            .define_value(dest_ident, ty)
            .map_err(|msg| self.semantic_error(dest_pos, msg))?;
        Ok(Instruction::Load(Load::load(dest, ty, ptr, volatile, align)))
    }

    /// Parse a `store` instruction.
    ///
    /// ```text
    /// store_instruction := "store" "volatile"? value_type operand "," "ptr" operand ("," "align" IntegerLiteral)?
    /// ```
    fn parse_store(&mut self, ctx: &mut FunctionContext) -> Result<Instruction, ParseError> {
        self.expect("'store'", |t| matches!(t, TokenKind::Store))?;
        let volatile = self.consume_if(|t| matches!(t, TokenKind::Volatile));
        let ty = self.parse_value_type()?;
        let value = self.parse_operand(ctx, ty)?;
        self.expect("','", |t| matches!(t, TokenKind::Comma))?;
        self.expect("'ptr'", |t| matches!(t, TokenKind::Ptr))?;
        let ptr = self.parse_operand(ctx, Type::Ptr { addrspace: 0 })?;
        let align = self.parse_optional_align()?;
        Ok(Instruction::Store(Store::store(
            ty, value, ptr, volatile, align,
        )))
    }

    /// Parse a direct `call` instruction.
    ///
    /// ```text
    /// call_instruction := "call" type global_identifier "(" call_args? ")"
    /// call_args        := call_arg ("," call_arg)*
    /// call_arg         := value_type operand
    /// ```
    fn parse_call(
        &mut self,
        mod_ctx: &mut ModuleContext,
        ctx: &mut FunctionContext,
        dest: Option<(Identifier, usize)>,
    ) -> Result<Instruction, ParseError> {
        self.expect("'call'", |t| matches!(t, TokenKind::Call))?;
        let ret_ty_pos = self.pos;
        let return_type = self.parse_type()?;
        if dest.is_some() && return_type == Type::Void {
            return Err(self.semantic_error(
                ret_ty_pos,
                "cannot assign void call result to local value",
            ));
        }
        let callee_pos = self.pos;
        let callee_name = self.parse_global()?;
        let callee = mod_ctx
            .get_or_reserve_function(callee_name.clone())
            .map_err(|msg| self.semantic_error(callee_pos, msg))?;

        self.expect("'('", |t| matches!(t, TokenKind::Lparen))?;
        let mut args = Vec::new();
        let mut arg_tys = Vec::new();
        if !matches!(self.peek(), Some(TokenKind::Rparen)) {
            loop {
                let arg_ty = self.parse_value_type()?;
                let arg_val = self.parse_operand(ctx, arg_ty)?;
                arg_tys.push(arg_ty);
                args.push((arg_ty, arg_val));
                if !self.consume_if(|t| matches!(t, TokenKind::Comma)) {
                    break;
                }
            }
        }
        self.expect("')'", |t| matches!(t, TokenKind::Rparen))?;

        mod_ctx.pending_calls.push(PendingCall {
            callee_id: callee,
            callee_name,
            ret_ty: return_type,
            arg_tys,
            pos: callee_pos,
        });

        let dest = match dest {
            Some((dest_ident, dest_pos)) => Some(
                ctx.define_value(dest_ident, return_type)
                    .map_err(|msg| self.semantic_error(dest_pos, msg))?,
            ),
            None => None,
        };

        Ok(Instruction::Call(Call::call(
            dest,
            callee,
            return_type,
            args,
        )))
    }

    /// Parse a single non-phi SSA instruction.
    ///
    /// ```text
    /// instruction := store_instruction
    ///              | call_instruction
    ///              | local_identifier "=" (binary_instruction | load_instruction | call_instruction)
    ///
    /// binary_instruction :=
    ///     wrapping_opcode wrap_flags binary_rhs
    ///   | exact_opcode "exact"? binary_rhs
    ///   | plain_opcode binary_rhs
    ///   | "or" "disjoint"? binary_rhs
    ///   | "icmp" "samesign"? cond binary_rhs
    ///
    /// wrapping_opcode := "add" | "sub" | "mul" | "shl"
    /// exact_opcode    := "udiv" | "sdiv" | "lshr" | "ashr"
    /// plain_opcode    := "urem" | "srem" | "and" | "xor"
    /// cond            := "eq" | "ne" | "ugt" | "uge" | "ult" | "ule" | "sgt" | "sge" | "slt"
    ///                  | "sle"
    /// ```
    fn parse_instruction(
        &mut self,
        mod_ctx: &mut ModuleContext,
        ctx: &mut FunctionContext,
    ) -> Result<Instruction, ParseError> {
        match self.peek() {
            Some(TokenKind::Store) => return self.parse_store(ctx),
            Some(TokenKind::Call) => return self.parse_call(mod_ctx, ctx, None),
            Some(TokenKind::Local(_)) => {}
            _ => return Err(self.error("instruction or local identifier")),
        }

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
            TokenKind::Load => self.parse_load(ctx, dest_ident, dest_pos),
            TokenKind::Call => self.parse_call(mod_ctx, ctx, Some((dest_ident, dest_pos))),
            TokenKind::Phi => Err(self.semantic_error(
                self.pos,
                "phi instructions must appear at the beginning of a basic block",
            )),
            _ => Err(self.error("instruction opcode")),
        }
    }

    /// Parse a basic-block terminator. Currently, only `ret` or `br`.
    ///
    /// ```text
    /// terminator := "ret" "void"
    ///             | "ret" value_type operand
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
    /// operand := local_identifier | IntegerLiteral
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
                if matches!(ty, Type::Ptr { .. }) {
                    return Err(self.semantic_error(
                        op_pos,
                        format!("integer literal {raw:?} cannot be used as pointer type {ty:?}"),
                    ));
                }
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
