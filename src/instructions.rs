use crate::ssa::{BlockID, FunctionID, Operand, ValueID};
use crate::types::Type;

/// The following instructions use this information: add, sub, mul, shl
///
/// It is used so that if the flags are present and the denoted form of wrap occurs,
/// the value is poisoned. Used as a compiler optimization.
#[derive(Debug, PartialEq)]
pub struct WrapFlags {
    pub nuw: bool,
    pub nsw: bool,
}

macro_rules! oper {
    ( $ ($struct_name:ident => $fn_name:ident),* ) => {
        $(
            #[derive(Debug, PartialEq)]
            pub struct $struct_name {
            pub lhs: Operand,
            pub rhs: Operand,
            pub dest: ValueID,
            pub ty: Type,
        }

        impl $struct_name {
            #[allow(clippy::self_named_constructors)]
            pub fn $fn_name(lhs: Operand, rhs: Operand, dest: ValueID, ty: Type) -> $struct_name {
                $struct_name { lhs, rhs, dest, ty }
            }
        })*
    };
}

macro_rules! oper_wrap_flag {
    ( $ ($struct_name:ident => $fn_name:ident),* ) => {
        $(
            #[derive(Debug, PartialEq)]
            pub struct $struct_name {
            pub lhs: Operand,
            pub rhs: Operand,
            pub dest: ValueID,
            pub ty: Type,
            pub flags: WrapFlags,
        }

        impl $struct_name {
            #[allow(clippy::self_named_constructors)]
            pub fn $fn_name(lhs: Operand, rhs: Operand, dest: ValueID, ty: Type, flags: WrapFlags) -> $struct_name {
                $struct_name { lhs, rhs, dest, ty, flags }
            }
        })*
    };
}

macro_rules! oper_exact {
    ( $ ($struct_name:ident => $fn_name:ident),* ) => {
        $(
            #[derive(Debug, PartialEq)]
            pub struct $struct_name {
            pub lhs: Operand,
            pub rhs: Operand,
            pub dest: ValueID,
            pub ty: Type,
            pub exact: bool,
        }

        impl $struct_name {
            #[allow(clippy::self_named_constructors)]
            pub fn $fn_name(lhs: Operand, rhs: Operand, dest: ValueID, ty: Type, exact: bool) -> $struct_name {
                $struct_name { lhs, rhs, dest, ty, exact }
            }
        })*
    };
}

macro_rules! oper_disjoint {
    ( $ ($struct_name:ident => $fn_name:ident),* ) => {
        $(
            #[derive(Debug, PartialEq)]
            pub struct $struct_name {
            pub lhs: Operand,
            pub rhs: Operand,
            pub dest: ValueID,
            pub ty: Type,
            pub disjoint: bool,
        }

        impl $struct_name {
            #[allow(clippy::self_named_constructors)]
            pub fn $fn_name(lhs: Operand, rhs: Operand, dest: ValueID, ty: Type, disjoint: bool) -> $struct_name {
                $struct_name { lhs, rhs, dest, ty, disjoint }
            }
        })*
    };
}

#[derive(Debug, PartialEq)]
pub enum Cond {
    Eq,
    Ne,
    UGT,
    UGE,
    ULT,
    ULE,
    SGT,
    SGE,
    SLT,
    SLE,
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

impl ICmp {
    #[allow(clippy::self_named_constructors)]
    pub fn icmp(
        lhs: Operand,
        rhs: Operand,
        dest: ValueID,
        ty: Type,
        cond: Cond,
        samesign: bool,
    ) -> ICmp {
        ICmp {
            lhs,
            rhs,
            dest,
            ty,
            cond,
            samesign,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Phi {
    pub dest: ValueID,
    pub ty: Type,
    pub incoming: Vec<(Operand, BlockID)>,
}

impl Phi {
    #[allow(clippy::self_named_constructors)]
    pub fn phi(dest: ValueID, ty: Type, incoming: Vec<(Operand, BlockID)>) -> Phi {
        Phi { dest, ty, incoming }
    }
}

#[derive(Debug, PartialEq)]
pub struct Load {
    pub dest: ValueID,
    pub ty: Type,
    pub ptr: Operand,
    pub volatile: bool,
    pub align: Option<u64>,
}

impl Load {
    #[allow(clippy::self_named_constructors)]
    pub fn load(
        dest: ValueID,
        ty: Type,
        ptr: Operand,
        volatile: bool,
        align: Option<u64>,
    ) -> Load {
        Load {
            dest,
            ty,
            ptr,
            volatile,
            align,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Store {
    pub ty: Type,
    pub value: Operand,
    pub ptr: Operand,
    pub volatile: bool,
    pub align: Option<u64>,
}

impl Store {
    #[allow(clippy::self_named_constructors)]
    pub fn store(
        ty: Type,
        value: Operand,
        ptr: Operand,
        volatile: bool,
        align: Option<u64>,
    ) -> Store {
        Store {
            ty,
            value,
            ptr,
            volatile,
            align,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Call {
    pub dest: Option<ValueID>,
    pub callee: FunctionID,
    pub return_type: Type,
    pub args: Vec<(Type, Operand)>,
}

impl Call {
    #[allow(clippy::self_named_constructors)]
    pub fn call(
        dest: Option<ValueID>,
        callee: FunctionID,
        return_type: Type,
        args: Vec<(Type, Operand)>,
    ) -> Call {
        Call {
            dest,
            callee,
            return_type,
            args,
        }
    }
}

oper!(Urem => urem, Srem => srem, And => and, Xor => xor);
oper_wrap_flag!(Add => add, Sub => sub, Mul => mul,  Shl => shl);
oper_exact!(Udiv => udiv, Sdiv => sdiv, Lshr => lshr, Ashr => ashr);
oper_disjoint!(Or => or);

#[derive(Debug, PartialEq)]
pub enum Instruction {
    /// <https://llvm.org/docs/LangRef.html#add-instruction>
    Add(Add),
    /// <https://llvm.org/docs/LangRef.html#sub-instruction>
    Sub(Sub),
    /// <https://llvm.org/docs/LangRef.html#mul-instruction>
    Mul(Mul),
    /// <https://llvm.org/docs/LangRef.html#udiv-instruction>
    Udiv(Udiv),
    /// <https://llvm.org/docs/LangRef.html#sdiv-instruction>
    Sdiv(Sdiv),
    /// <https://llvm.org/docs/LangRef.html#urem-instruction>
    Urem(Urem),
    /// <https://llvm.org/docs/LangRef.html#srem-instruction>
    Srem(Srem),
    /// <https://llvm.org/docs/LangRef.html#shl-instruction>
    Shl(Shl),
    /// <https://llvm.org/docs/LangRef.html#lshr-instruction>
    Lshr(Lshr),
    /// <https://llvm.org/docs/LangRef.html#ashr-instruction>
    Ashr(Ashr),
    /// <https://llvm.org/docs/LangRef.html#and-instruction>
    And(And),
    /// <https://llvm.org/docs/LangRef.html#or-instruction>
    Or(Or),
    /// <https://llvm.org/docs/LangRef.html#xor-instruction>
    Xor(Xor),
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
