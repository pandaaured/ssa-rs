//! Module for printing our SSA IR not directly as data structures, but as LLVM
//! IR again. Allows for significantly more readability as the structures get
//! ever larger.

use std::collections::HashMap;
use std::fmt::{self, Write};

use crate::ssa::{BasicBlock, BlockID, Function, FunctionID, FunctionDecl, Module, Operand, Terminator, ValueID};
use crate::instructions::{BinOpFlags, Cond, Instruction, WrapFlags};
use crate::lex::{Identifier};
use crate::types::Type;

pub fn print_module(module: &Module) -> String {
    let mut out_string = String::new();
    let _ = write_module(&mut out_string, module);
    out_string
}

pub fn write_module(out: &mut impl Write, module: &Module) -> fmt::Result {
    for decl in &module.declarations {
        write_decl(out, decl)?;
    }

    if !module.declarations.is_empty() && !module.functions.is_empty() {
        writeln!(out)?;
    }

    let fn_names: HashMap<FunctionID, &Identifier> = module
        .declarations
        .iter()
        .map(|d| (d.id, &d.name))
        .chain(module.functions.iter().map(|f| (f.id, &f.name)))
        .collect();

    for (i, func) in module.functions.iter().enumerate() {
        if i > 0 {
            writeln!(out)?;
        }
        write_function(out, func, &fn_names)?;
    }

    Ok(())
}

pub fn write_decl(out: &mut impl Write, decl: &FunctionDecl) -> fmt::Result {
    write!(out, "declare {} @{}(", fmt_type(decl.return_type), fmt_ident(&decl.name))?;
    for (i, &ty) in decl.params.iter().enumerate() {
        if i > 0 {
            write!(out, ", ")?;
        }
        write!(out, "{}", fmt_type(ty))?;
    }
    writeln!(out, ")")
}

fn write_function(out: &mut impl Write, func: &Function, fn_names: &HashMap<FunctionID, &Identifier>) -> fmt::Result {
    let block_labels: HashMap<BlockID, String> = func
        .blocks
        .iter()
        .map(|b| {
            let label = b.name.clone().unwrap_or_else(|| format!("bb{}", b.id.0));
            (b.id, label)
        })
        .collect();

    let val_name = |id: ValueID| -> String {
        func.value_names
            .get(&id)
            .map(|ident| format!("%{}", fmt_ident(ident)))
            .unwrap_or_else(|| format!("%v{}", id.0))
    };

    write!(out, "define {} @{}(", fmt_type(func.return_type), fmt_ident(&func.name))?;
    for (i, &param) in func.params.iter().enumerate() {
        if i > 0 {
            write!(out, ", ")?;
        }
        let ty = func.value_types[&param];
        write!(out, "{} {}", fmt_type(ty), val_name(param))?;
    }
    writeln!(out, ") {{")?;

    for block in &func.blocks {
        write_block(out, func, block, &block_labels, fn_names, &val_name)?;
    }
    writeln!(out, "}}")
}

fn write_block(
    out: &mut impl Write,
    func: &Function,
    block: &BasicBlock,
    block_labels: &HashMap<BlockID, String>,
    fn_names: &HashMap<FunctionID, &Identifier>,
    val_name: &dyn Fn(ValueID) -> String
) -> fmt::Result {
    if let Some(name) = &block.name {
        writeln!(out, "{name}:")?;
    } else if block.id != func.entry {
        writeln!(out, "{}:", block_labels[&block.id])?;
    }

    for inst in block.phis.iter().chain(&block.instructions) {
        write_instruction(out, inst, block_labels, fn_names, val_name)?;
    }
    write_terminator(out, func, &block.terminator, block_labels, val_name)
}

fn write_operand(
    out: &mut impl Write,
    op: &Operand,
    val_name: &dyn Fn(ValueID) -> String
) -> fmt::Result { 
    match op {
        Operand::Value(id) => write!(out, "{}", val_name(*id)),
        Operand::Constant { value, .. } => write!(out, "{value}")
    }
}

fn write_wrap_flags(out: &mut impl Write, flags: &WrapFlags) -> fmt::Result { 
    if flags.nuw { write!(out, " nuw")?; }
    if flags.nsw { write!(out, " nsw")?; }
    Ok(())
}

fn write_instruction<W: Write>(
    out: &mut W,
    inst: &Instruction,
    block_labels: &HashMap<BlockID, String>,
    fn_names: &HashMap<FunctionID, &Identifier>,
    val_name: &dyn Fn(ValueID) -> String
) -> fmt::Result { 
    match inst {
        Instruction::Binary(i) => {
            write!(out, "  {} = {}", val_name(i.dest), i.op.as_str())?;
            match &i.flags {
                BinOpFlags::None => {}
                BinOpFlags::Wrap(flags) => write_wrap_flags(out, flags)?,
                BinOpFlags::Exact => write!(out, " exact")?,
                BinOpFlags::Disjoint => write!(out, " disjoint")?,
            }
            write!(out, " {} ", fmt_type(i.ty))?;
            write_operand(out, &i.lhs, val_name)?;
            write!(out, ", ")?;
            write_operand(out, &i.rhs, val_name)?;
            writeln!(out)
        }
        Instruction::ICmp(i) => {
            let cond = match i.cond {
                Cond::Eq => "eq", Cond::Ne => "ne",
                Cond::UGT => "ugt", Cond::UGE => "uge", Cond::ULT => "ult", Cond::ULE => "ule",
                Cond::SGT => "sgt", Cond::SGE => "sge", Cond::SLT => "slt", Cond::SLE => "sle"
            };
            write!(out, "  {} = icmp", val_name(i.dest))?;
            if i.samesign { write!(out, " samesign")?; }
            write!(out, " {cond} {} ", fmt_type(i.ty))?;
            write_operand(out, &i.lhs, val_name)?;
            write!(out, ", ")?;
            write_operand(out, &i.rhs, val_name)?;
            writeln!(out)
        }
        Instruction::Phi(i) => {
            write!(out, "  {} = phi {}", val_name(i.dest), fmt_type(i.ty))?;
            for (idx, (val, bb)) in i.incoming.iter().enumerate() {
                if idx > 0 {
                    write!(out, ",")?;
                }
                write!(out, " [ ")?;
                write_operand(out, val, val_name)?;
                write!(out, ", %{} ]", block_labels[bb])?;
            }
            writeln!(out)
        }
        Instruction::Load(i) => {
            write!(out, "  {} = load", val_name(i.dest))?;
            if i.volatile {
                write!(out, " volatile")?;
            }
            write!(out, " {}, ptr ", fmt_type(i.ty))?;
            write_operand(out, &i.ptr, val_name)?;
            if let Some(align) = i.align {
                write!(out, ", align {align}")?;
            }
            writeln!(out)
        }
        Instruction::Store(i) => {
            write!(out, "  store")?;
            if i.volatile {
                write!(out, " volatile")?;
            }
            write!(out, " {} ", fmt_type(i.ty))?;
            write_operand(out, &i.value, val_name)?;
            write!(out, ", ptr ")?;
            write_operand(out, &i.ptr, val_name)?;
            if let Some(align) = i.align {
                write!(out, ", align {align}")?;
            }
            writeln!(out)
        }
        Instruction::Call(i) => {
            write!(out, "  ")?;
            if let Some(dest) = i.dest {
                write!(out, "{} = ", val_name(dest))?;
            }
            write!(
                out,
                "call {} @{}(",
                fmt_type(i.return_type),
                fmt_ident(fn_names[&i.callee])
            )?;
            for (idx, (ty, arg)) in i.args.iter().enumerate() {
                if idx > 0 {
                    write!(out, ", ")?;
                }
                write!(out, "{} ", fmt_type(*ty))?;
                write_operand(out, arg, val_name)?;
            }
            writeln!(out, ")")
        }
    }
}

fn write_terminator(
    out: &mut impl Write,
    func: &Function,
    term: &Terminator,
    block_labels: &HashMap<BlockID, String>,
    val_name: &dyn Fn(ValueID) -> String
) -> fmt::Result { 
    match term {
        Terminator::Return(None) => writeln!(out, "  ret void"),
        Terminator::Return(Some(op)) => {
            write!(out, "  ret {} ", fmt_type(func.return_type))?;
            write_operand(out, op, val_name)?;
            writeln!(out)
        }
        Terminator::Branch(target) => writeln!(out, "  br label %{}", block_labels[target]),
        Terminator::ConditionalBranch { condition, then_block, else_block } => {
            write!(out, "  br i1 ")?;
            write_operand(out, condition, val_name)?;
            writeln!(out, ", label %{}, label %{}", block_labels[then_block], block_labels[else_block])
        }
    }
}

fn fmt_type(ty: Type) -> String { 
    match ty {
        Type::Void => "void".into(),
        Type::Int(b) => format!("i{b}"),
        Type::Ptr { addrspace: 0 } => "ptr".into(),
        Type::Ptr { addrspace } => format!("ptr addrspace({addrspace})")
    }
}

fn fmt_ident(ident: &Identifier) -> String {
    match ident {
        Identifier::Named(s) => s.clone(),
        Identifier::Numbered(n) => n.to_string()
    }
}

