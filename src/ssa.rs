//! SSA IR data structures and internal representations.
//!
//! Suppose we have the following LLVM IR and would like to represent it as a
//! collection of data structures such that we can parse it, apply transformations
//! onto it, and optimize it.
//!
//! ```ll
//! define i32 @add(i32 x, i32 y) {
//!   %add = add i32 %x, %y
//!   ret i32 %add
//! }
//! ```
//! This function does not have any control flow constructs, so it suffices to
//! encode the above as a basic block. Our representation of basic blocks includes
//! a terminator at the end.
//!
//! We describe below how we encode this function in our implementation of SSA.
//! At the top level, we have the Module which is analogous to the "Translation Unit".
//! This contains all of the functions defined in our program.
//!
//! ```text
//!         Module --v
//! -----------------------------
//! |         Function          |
//! |         Function          |
//! |         Function          |
//! -----------------------------
//! ```

use std::collections::HashMap;

use crate::instructions::Instruction;
use crate::lex::Identifier;
use crate::types::Type;

/// A unique identifier for each value in a function.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ValueID(pub u32);

/// A unique identifier for each basic block in a function
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockID(pub u32);

/// A unique identifier for each function in a module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FunctionID(pub u32);

/// A forward or external declaration equivalent in LLVM IR.
#[derive(Debug, PartialEq)]
pub struct FunctionDecl {
    /// The unique `u32` ID for the `FunctionDecl` within the
    /// owning module's scope.
    pub id: FunctionID,
    /// The unique `String` ID for the `FunctionDecl` within the
    /// owning module's scope.
    pub name: Identifier,
    /// The parameters for the `FunctionDecl`. Since this is a declaration, we
    /// do not need to name the arguments, only provide their types.
    pub params: Vec<Type>,
    /// The return type for the `FunctionDecl`.
    pub return_type: Type,
}

/// The coarsest granularity for program representation currently supported by
/// the IR. A module simply contains the functions and declarations that a
/// program needs to run.
#[derive(Debug, PartialEq)]
pub struct Module {
    /// Declarations associated with a module. A declaration has the following
    /// appearance:
    ///
    /// ```ll
    /// declare void @main()
    /// ```
    pub declarations: Vec<FunctionDecl>,
    /// Function definitions associated with a module. A function has the following
    /// appearance:
    ///
    /// ```ll
    /// define void @main() {
    ///   ret void
    /// }
    /// ```
    pub functions: Vec<Function>,
}

/// Represents a function. Each function has a unique identifier.
/// Consider again the example
///
/// ```ll
/// define i32 @add(i32 x, i32 y) {
///   %add = add i32 %x, %y
///   ret i32 %add
/// }
/// ```
///
/// The return type is `i32` in LLVM IR, so we communicate this by using Type::Int(32)
/// as the return_type field's value.
#[derive(Debug, PartialEq)]
pub struct Function {
    /// The unique `u32` ID for the `Function` within the owning module's scope.
    pub id: FunctionID,
    /// The unique `String` ID for the `Function` within the owning module's scope.
    pub name: Identifier,
    /// The collection of unique `u32` IDs of arguments to the function within
    /// the owning function's scope.
    ///
    /// Consider the following program:
    ///
    /// ```ll
    /// define i32 @sum(i32 %n) {
    /// entry:
    ///   br label %loop
    ///
    /// loop:
    ///   %i = phi i32 [ 0, %entry ], [ %next, %loop ]
    ///   %next = add i32 %i, 1
    ///   %done = icmp eq i32 %next, %n
    ///   br i1 %done, label %exit, label %loop
    ///
    /// exit:
    ///   ret i32 %next
    /// }
    ///
    /// There is one parameter. It is `i32 %n`.
    /// ```
    pub params: Vec<ValueID>,
    /// The return type for the `Function`.
    pub return_type: Type,
    /// The basic block where execution begins.
    ///
    /// Consider the following program:
    ///
    /// ```ll
    /// define i32 @sum(i32 %n) {
    /// entry:
    ///   br label %loop
    ///
    /// loop:
    ///   %i = phi i32 [ 0, %entry ], [ %next, %loop ]
    ///   %next = add i32 %i, 1
    ///   %done = icmp eq i32 %next, %n
    ///   br i1 %done, label %exit, label %loop
    ///
    /// exit:
    ///   ret i32 %next
    /// }
    /// ```
    pub entry: BlockID,
    /// The list of basic blocks that are used to build the function.
    ///
    /// Consider the following program:
    /// ```ll
    /// define i32 @sum(i32 %n) {
    /// entry:
    ///   br label %loop
    ///
    /// loop:
    ///   %i = phi i32 [ 0, %entry ], [ %next, %loop ]
    ///   %next = add i32 %i, 1
    ///   %done = icmp eq i32 %next, %n
    ///   br i1 %done, label %exit, label %loop
    ///
    /// exit:
    ///   ret i32 %next
    /// }
    /// ```
    ///
    /// The list of basic blocks would contain the following content:
    /// `["entry" block, "loop" block, "exit" block]`.
    pub blocks: Vec<BasicBlock>,
    /// An association between every value or variable defined in the
    /// function's scope and a type.
    ///
    /// Consider the following program:
    ///
    /// ```ll
    /// define i32 @sum(i32 %n) {
    /// entry:
    ///   br label %loop
    ///
    /// loop:
    ///   %i = phi i32 [ 0, %entry ], [ %next, %loop ]
    ///   %next = add i32 %i, 1
    ///   %done = icmp eq i32 %next, %n
    ///   br i1 %done, label %exit, label %loop
    ///
    /// exit:
    ///   ret i32 %next
    /// }
    /// ```
    ///
    /// We have four local variables in our function. We create a bijective correspondence
    /// between local variables and unique `u32` IDs in the following way:
    /// + `ValueID(0) => i32`
    /// + `ValueID(1) => i32`
    /// + `ValueID(2) => i32`
    /// + `ValueID(3) => i1`
    pub value_types: HashMap<ValueID, Type>,
    /// An association between every value and its name.
    ///
    /// Consider the following program:
    ///
    /// ```ll
    /// define i32 @sum(i32 %n) {
    /// entry:
    ///   br label %loop
    ///
    /// loop:
    ///   %i = phi i32 [ 0, %entry ], [ %next, %loop ]
    ///   %next = add i32 %i, 1
    ///   %done = icmp eq i32 %next, %n
    ///   br i1 %done, label %exit, label %loop
    ///
    /// exit:
    ///   ret i32 %next
    /// }
    /// ```
    ///
    /// We have four local variables in our function. We create a bijective correspondence
    /// between local variables and unique `u32` IDs in the following way:
    /// + `ValueID(0) => %n`
    /// + `ValueID(1) => %i`
    /// + `ValueID(2) => %next`
    /// + `ValueID(3) => %done`
    ///
    /// Since all of the above local variables have alphabetical names, they would be
    /// represented as `Identifier::Named(name)`.
    pub value_names: HashMap<ValueID, Identifier>,
}

/// Operands for instructions. For reference, the definition of an operand per
/// <en.wikipedia.org/wiki/Operand> is "the object of a mathematical operation".
/// Hence, Instructions like `add` act on operands:
/// ```txt
/// (2 + 2)
///  |   |
///  ^   ^
/// Operands
/// ```
#[derive(Debug, PartialEq)]
pub enum Operand {
    /// A local variable that corresponds to a ValueID within the owning function's
    /// scope.
    Value(ValueID),
    /// A constant value.
    Constant { ty: Type, value: i64 },
}

/// The minimal unit of structure in the SSA representation of a program.
/// In our model of SSA, we provide each block with an ID for lookup, a collection of
/// phi nodes to indicate possible control flow, a collection of instructions to
/// perform, and a terminator determining to where control flows after
/// traversing the block.
#[derive(Debug, PartialEq)]
pub struct BasicBlock {
    /// The unique `u32` ID for the `BasicBlock` within the owning
    /// function's scope.
    pub id: BlockID,
    /// The unique optional `String` ID for the `BasicBlock` within the
    /// owning function's scope.
    pub name: Option<String>,
    pub phis: Vec<Instruction>,
    pub instructions: Vec<Instruction>,
    pub terminator: Terminator,
}

/// The terminator of a basic block functions to determine how control is passed
/// from the basic block to other parts of the program. This can be done in several
/// ways:
///
/// 1) it can exit the current function, returning a value optionally;
/// 2) it can transfer control over to another basic block unconditionally akin to
///    a jump instruction;
/// 3) it can conditionally branch and choose between two basic
///    blocks based on some condition.
#[derive(Debug, PartialEq)]
pub enum Terminator {
    /// A return statement. Note that these exit the current _function_ in addition
    /// to transferring control out of the current basic block.
    Return(Option<Operand>),
    /// A branch statement. Unconditionally jumps to another basic block.
    Branch(BlockID),
    /// A conditional branch statement.
    ConditionalBranch {
        /// The condition which will determine where control is transferred to.
        condition: Operand,
        /// The block jumped to if the condition is satisfied.
        then_block: BlockID,
        /// The block jumped to if the condition is not satisfied.
        else_block: BlockID,
    },
}
