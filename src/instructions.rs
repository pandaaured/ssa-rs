//! Instructions for LLVM IR.

use crate::ssa::{BlockID, FunctionID, Operand, ValueID};
use crate::types::Type;

/// Binary operations and bitwise binary operations per the definitions in the LLVM
/// language reference.
///
/// References:
/// + Binary operations: <https://llvm.org/docs/LangRef.html#binary-operations>
/// + Bitwise binary operations: <https://llvm.org/docs/LangRef.html#bitwise-binary-operations>
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BinOp {
    /// ===---- BINARY OPERATION ----===
    /// Reference: <https://llvm.org/docs/LangRef.html#add-instruction>
    /// ```ll
    /// <result> = add <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = add nuw <ty> <op1>, <op2>     ; yields ty:result
    /// <result> = add nsw <ty> <op1>, <op2>     ; yields ty:result
    /// <result> = add nuw nsw <ty> <op1>, <op2> ; yields ty:result
    /// ```
    Add,
    /// ===---- BINARY OPERATION ----===
    /// Reference: <https://llvm.org/docs/LangRef.html#sub-instruction>
    /// ```ll
    /// <result> = sub <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = sub nuw <ty> <op1>, <op2>     ; yields ty:result
    /// <result> = sub nsw <ty> <op1>, <op2>     ; yields ty:result
    /// <result> = sub nuw nsw <ty> <op1>, <op2> ; yields ty:result
    /// ```
    Sub,
    /// ===---- BINARY OPERATION ----===
    /// Reference: <https://llvm.org/docs/LangRef.html#mul-instruction>
    /// ```ll
    /// <result> = mul <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = mul nuw <ty> <op1>, <op2>     ; yields ty:result
    /// <result> = mul nsw <ty> <op1>, <op2>     ; yields ty:result
    /// <result> = mul nuw nsw <ty> <op1>, <op2> ; yields ty:result
    /// ```
    Mul,
    /// ===---- BINARY OPERATION ----===
    /// Reference: <https://llvm.org/docs/LangRef.html#udiv-instruction>
    /// ```ll
    /// <result> = udiv <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = udiv exact <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Udiv,
    /// ===---- BINARY OPERATION ----===
    /// Reference: <https://llvm.org/docs/LangRef.html#sdiv-instruction>
    /// ```ll
    /// <result> = sdiv <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = sdiv exact <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Sdiv,
    /// ===---- BINARY OPERATION ----===
    /// Reference: <https://llvm.org/docs/LangRef.html#urem-instruction>
    /// ```ll
    /// <result> = urem <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Urem,
    /// ===---- BINARY OPERATION ----===
    /// Reference: <https://llvm.org/docs/LangRef.html#srem-instruction>
    /// ```ll
    /// <result> = srem <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Srem,
    /// ===---- BITWISE BINARY OPERATION ----===
    /// Reference: <https://llvm.org/docs/LangRef.html#shl-instruction>
    /// ```ll
    /// <result> = shl <ty> <op1>, <op2>           ; yields ty:result
    /// <result> = shl nuw <ty> <op1>, <op2>       ; yields ty:result
    /// <result> = shl nsw <ty> <op1>, <op2>       ; yields ty:result
    /// <result> = shl nuw nsw <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Shl,
    /// ===---- BITWISE BINARY OPERATION ----===
    /// Reference: <https://llvm.org/docs/LangRef.html#lshr-instruction>
    /// ```ll
    /// <result> = lshr <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = lshr exact <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Lshr,
    /// ===---- BITWISE BINARY OPERATION ----===
    /// Reference: <https://llvm.org/docs/LangRef.html#ashr-instruction>
    /// ```ll
    /// <result> = ashr <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = ashr exact <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Ashr,
    /// ===---- BITWISE BINARY OPERATION ----===
    /// Reference: <https://llvm.org/docs/LangRef.html#and-instruction>
    /// ```ll
    /// <result> = and <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    And,
    /// ===---- BITWISE BINARY OPERATION ----===
    /// Reference: <https://llvm.org/docs/LangRef.html#or-instruction>
    /// ```ll
    /// <result> = or <ty> <op1>, <op2>   ; yields ty:result
    /// <result> = or disjoint <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Or,
    /// ===---- BITWISE BINARY OPERATION ----===
    /// Reference: <https://llvm.org/docs/LangRef.html#xor-instruction>
    /// ```ll
    /// <result> = xor <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Xor
}

impl BinOp {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Sub => "sub",
            Self::Mul => "mul",
            Self::Udiv => "udiv",
            Self::Sdiv => "sdiv",
            Self::Urem => "urem",
            Self::Srem => "srem",
            Self::Shl => "shl",
            Self::Lshr => "lshr",
            Self::Ashr => "ashr",
            Self::And => "and",
            Self::Or => "or",
            Self::Xor => "xor",
        }
    }
}

/// Flags that can be present in binary operations. Note that these flags are
/// mutually exclusive. Multiple variants of BinOpFlag cannot occur in the same
/// instruction.
#[derive(Debug, PartialEq)]
pub enum BinOpFlags {
    /// Behavior of binary operations is as expected according to the LangRef.
    None,
    /// If either `nuw` (no unsigned wrap) or `nsw` (no signed wrap) is `true`, 
    /// then if such behavior occurs, the value is poisoned. This is done for
    /// compiler optimization purposes. TODO: add poison at a future date.
    Wrap(WrapFlags),
    Exact,
    Disjoint
}

/// Flags that can be present in arithmetic operations that can overflow and wrap
/// around. If either of these flags is `true`, poison any values that meet the
/// requirements of the flags for compiler optimization.
#[derive(Debug, PartialEq)]
pub struct WrapFlags {
    /// No unsigned wrap.
    pub nuw: bool,
    /// No signed wrap.
    pub nsw: bool,
}

/// Data for a binary instruction in the LLVM Language Reference.
#[derive(Debug, PartialEq)]
pub struct Binary {
    pub op: BinOp,
    pub lhs: Operand,
    pub rhs: Operand,
    pub dest: ValueID,
    pub ty: Type,
    pub flags: BinOpFlags
}

#[derive(Debug, PartialEq)]
pub struct ICmp {
    pub lhs: Operand,
    pub rhs: Operand,
    pub dest: ValueID,
    pub ty: Type,
    pub cond: Cond,
    pub samesign: bool,
}

/// The condition codes used as an argument to the `icmp` instruction.
/// Reference: <https://llvm.org/docs/LangRef.html#id324>
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cond {
    /// Equal.
    Eq,
    /// Not equal.
    Ne,
    /// Unsigned greater than.
    UGT,
    /// Unsigned greater than or equal.
    UGE,
    /// Unsigned less than.
    ULT,
    /// Unsigned less than or equal.
    ULE,
    /// Signed greater than.
    SGT,
    /// Signed greater than or equal.
    SGE,
    /// Signed less than.
    SLT,
    /// Signed less than or equal.
    SLE,
}

impl Cond {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Ne => "neq",
            Self::UGT => "ugt",
            Self::UGE => "uge",
            Self::ULT => "ult",
            Self::ULE => "ule",
            Self::SGT => "sgt",
            Self::SGE => "sge",
            Self::SLT => "slt",
            Self::SLE => "sle"
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Phi {
    pub dest: ValueID,
    pub ty: Type,
    pub incoming: Vec<(Operand, BlockID)>,
}

#[derive(Debug, PartialEq)]
pub struct Load {
    pub dest: ValueID,
    pub ty: Type,
    pub ptr: Operand,
    pub volatile: bool,
    pub align: Option<u64>,
}

#[derive(Debug, PartialEq)]
pub struct Store {
    pub ty: Type,
    pub value: Operand,
    pub ptr: Operand,
    pub volatile: bool,
    pub align: Option<u64>,
}

#[derive(Debug, PartialEq)]
pub struct Call {
    pub dest: Option<ValueID>,
    pub callee: FunctionID,
    pub return_type: Type,
    pub args: Vec<(Type, Operand)>,
}

#[derive(Debug, PartialEq)]
pub enum Instruction {
    /// A binary instruction.
    Binary(Binary),
    /// <https://llvm.org/docs/LangRef.html#icmp-instruction>
    ICmp(ICmp),
    /// <https://llvm.org/docs/LangRef.html#phi-instruction>
    Phi(Phi),
    /// <https://llvm.org/docs/LangRef.html#load-instruction>
    Load(Load),
    /// <https://llvm.org/docs/LangRef.html#store-instruction>
    Store(Store),
    /// <https://llvm.org/docs/LangRef.html#call-instruction>
    Call(Call),
}
