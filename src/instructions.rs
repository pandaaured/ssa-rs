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
    /// Reference: <https://llvm.org/docs/LangRef.html#add-instruction>
    /// ```ll
    /// ===---- BINARY OPERATION ----===
    /// <result> = add <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = add nuw <ty> <op1>, <op2>     ; yields ty:result
    /// <result> = add nsw <ty> <op1>, <op2>     ; yields ty:result
    /// <result> = add nuw nsw <ty> <op1>, <op2> ; yields ty:result
    /// ```
    Add,
    /// Reference: <https://llvm.org/docs/LangRef.html#sub-instruction>
    /// ```ll
    /// ===---- BINARY OPERATION ----===
    /// <result> = sub <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = sub nuw <ty> <op1>, <op2>     ; yields ty:result
    /// <result> = sub nsw <ty> <op1>, <op2>     ; yields ty:result
    /// <result> = sub nuw nsw <ty> <op1>, <op2> ; yields ty:result
    /// ```
    Sub,
    /// Reference: <https://llvm.org/docs/LangRef.html#mul-instruction>
    /// ```ll
    /// ===---- BINARY OPERATION ----===
    /// <result> = mul <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = mul nuw <ty> <op1>, <op2>     ; yields ty:result
    /// <result> = mul nsw <ty> <op1>, <op2>     ; yields ty:result
    /// <result> = mul nuw nsw <ty> <op1>, <op2> ; yields ty:result
    /// ```
    Mul,
    /// Reference: <https://llvm.org/docs/LangRef.html#udiv-instruction>
    /// ```ll
    /// ===---- BINARY OPERATION ----===
    /// <result> = udiv <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = udiv exact <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Udiv,
    /// Reference: <https://llvm.org/docs/LangRef.html#sdiv-instruction>
    /// ```ll
    /// ===---- BINARY OPERATION ----===
    /// <result> = sdiv <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = sdiv exact <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Sdiv,
    /// Reference: <https://llvm.org/docs/LangRef.html#urem-instruction>
    /// ```ll
    /// ===---- BINARY OPERATION ----===
    /// <result> = urem <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Urem,
    /// Reference: <https://llvm.org/docs/LangRef.html#srem-instruction>
    /// ```ll
    /// ===---- BINARY OPERATION ----===
    /// <result> = srem <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Srem,
    /// Reference: <https://llvm.org/docs/LangRef.html#shl-instruction>
    /// ```ll
    /// ===---- BITWISE BINARY OPERATION ----===
    /// <result> = shl <ty> <op1>, <op2>           ; yields ty:result
    /// <result> = shl nuw <ty> <op1>, <op2>       ; yields ty:result
    /// <result> = shl nsw <ty> <op1>, <op2>       ; yields ty:result
    /// <result> = shl nuw nsw <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Shl,
    /// Reference: <https://llvm.org/docs/LangRef.html#lshr-instruction>
    /// ```ll
    /// ===---- BITWISE BINARY OPERATION ----===
    /// <result> = lshr <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = lshr exact <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Lshr,
    /// Reference: <https://llvm.org/docs/LangRef.html#ashr-instruction>
    /// ```ll
    /// ===---- BITWISE BINARY OPERATION ----===
    /// <result> = ashr <ty> <op1>, <op2>         ; yields ty:result
    /// <result> = ashr exact <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Ashr,
    /// Reference: <https://llvm.org/docs/LangRef.html#and-instruction>
    /// ```ll
    /// ===---- BITWISE BINARY OPERATION ----===
    /// <result> = and <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    And,
    /// Reference: <https://llvm.org/docs/LangRef.html#or-instruction>
    /// ```ll
    /// ===---- BITWISE BINARY OPERATION ----===
    /// <result> = or <ty> <op1>, <op2>   ; yields ty:result
    /// <result> = or disjoint <ty> <op1>, <op2>   ; yields ty:result
    /// ```
    Or,
    /// Reference: <https://llvm.org/docs/LangRef.html#xor-instruction>
    /// ```ll
    /// ===---- BITWISE BINARY OPERATION ----===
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

/// Data representation of all optional/modifier flags in binary instructions
/// in LLVM IR. These include `nuw`, `nsw`, `exact`, and `disjoint`.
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

/// Data representation of `nuw` and `nsw` in LLVM IR.
#[derive(Debug, PartialEq)]
pub struct WrapFlags {
    /// No unsigned wrap.
    pub nuw: bool,
    /// No signed wrap.
    pub nsw: bool,
}

/// Data representation of binary instructions in LLVM IR. These include
/// `add`, `sub`, `mul`, `udiv`, `sdiv`, `urem`, `srem`, `shl`, `lshr`,
/// `ashr`, `and`, `or`, and `xor`.
///
/// # No flags
/// ```ll
/// %dest = urem i32 %foo, %bar
/// ```
/// + `op` corresponds to `urem`
/// + `lhs` corresponds to `%foo`,
/// + `rhs` corresponds to `%bar`
/// + `dest` corresponds to `%dest`
/// + `ty` corresponds to `i32` 
/// + `flags` is `None`, since no flags are present.
///
/// # Wrap flags
/// ```ll
/// %dest1 = sub nuw i32 %r1, %r2
/// %dest2 = sub nsw i32 %r1, %r2
/// %dest3 = sub nuw nsw i32 %r1, %r2
/// %dest4 = sub i32 %r1, %r2
/// ```
/// + `op` corresponds to `sub` in all cases.
/// + `lhs` corresponds to `%r1` in all cases.
/// + `rhs` corresponds to `%r2` in all cases.
/// + `dest` corresponds to `%dest1` in case 1, `%dest2` in case 2,  `%dest3` in case 3,
///    and `%dest4` in case 4.
/// + `ty` corresponds to `i32` in all cases.
/// + `flags` is `BinOpFlags::WrapFlags` with the following mappings: 
///   ```txt
///   "nuw"       => BinOpFlags(WrapFlags { nuw: true, nsw: false }) |
///   "nsw"       => BinOpFlags(WrapFlags { nuw: false, nsw: true }) |
///   "nuw" "nsw" => BinOpFlags(WrapFlags { nuw: true, nsw: true }) |
///   ""          => BinOpFlags(WrapFlags { nuw: false, nsw: false })
///   ```
///
///  # Exact/Disjoint flags
///  Similar setup as previous sections, presenting only special cases:
///  ```ll
///  %bar = or disjoint i32 %reg1, %reg2
///  %bar = lshr exact i32 %reg1, %reg2
///  ```
///  + In the `disjoint` case, `BinOpFlags::Disjoint`.
///  + In the `exact` case, `BinOpFlags::Exact`.
#[derive(Debug, PartialEq)]
pub struct Binary {
    /// `urem` in `%r = urem i32 %foo, %bar`.
    pub op: BinOp,
    /// `%foo` in `%r = urem i32 %foo, %bar`.
    pub lhs: Operand,
    /// `%bar` in `%r = urem i32 %foo, %bar`.
    pub rhs: Operand,
    /// `%r` in `%r = urem i32 %foo, %bar`.
    pub dest: ValueID,
    /// `i32` in `%r = urem i32 %foo, %bar`.
    pub ty: Type,
    /// `BinOpFlags::None` in `%r = urem i32 %foo, %bar`.
    pub flags: BinOpFlags
}

/// Data representation of `icmp` in LLVM IR.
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

/// Data representation of `phi` in LLVM IR.
#[derive(Debug, PartialEq)]
pub struct Phi {
    pub dest: ValueID,
    pub ty: Type,
    pub incoming: Vec<(Operand, BlockID)>,
}

/// Data representation of `load` in LLVM IR.
#[derive(Debug, PartialEq)]
pub struct Load {
    pub dest: ValueID,
    pub ty: Type,
    pub ptr: Operand,
    pub volatile: bool,
    pub align: Option<u64>,
}

/// Data representation of `store` in LLVM IR.
#[derive(Debug, PartialEq)]
pub struct Store {
    pub ty: Type,
    pub value: Operand,
    pub ptr: Operand,
    pub volatile: bool,
    pub align: Option<u64>,
}

/// Data representation of `call` in LLVM IR.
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
