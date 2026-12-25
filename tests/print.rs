//! PRINTER TESTING
//!
//! This module tests printing `ssa-rs` IR data structures back into LLVM IR text
//! via `ssa_rs::print::{print_module, write_decl}`.
//!
//! Tests check exact emitted LLVM IR strings as well as `parse -> print -> parse`
//! round-trip equality.

mod common;

use std::collections::HashMap;

use common::parse_ir;
use ssa_rs::instructions::{Add, Instruction, WrapFlags};
use ssa_rs::lex::Identifier;
use ssa_rs::print::{print_module, write_decl};
use ssa_rs::ssa::{
    BasicBlock, BlockID, Function, FunctionDecl, FunctionID, Module, Operand, Terminator, ValueID,
};
use ssa_rs::types::Type;

/// EXPECTED PASS
///
/// An empty module prints as an empty string.
#[test]
fn print_succ_empty_module() {
    let module = Module {
        declarations: Vec::new(),
        functions: Vec::new(),
    };
    assert_eq!(print_module(&module), "");
}

/// EXPECTED PASS
///
/// Prints a declaration with no params, unnamed mixed params, and a numbered global.
#[test]
fn print_succ_declarations() {
    let decls = [
        FunctionDecl {
            id: FunctionID(0),
            name: Identifier::Named("initialize".into()),
            params: vec![],
            return_type: Type::Void,
        },
        FunctionDecl {
            id: FunctionID(1),
            name: Identifier::Named("read_byte".into()),
            params: vec![Type::Int(1), Type::Int(16), Type::Int(32), Type::Ptr { addrspace: 0 }],
            return_type: Type::Int(8),
        },
        FunctionDecl {
            id: FunctionID(2),
            name: Identifier::Numbered(0),
            params: vec![Type::Int(32), Type::Int(64)],
            return_type: Type::Int(64),
        },
    ];

    let mut out = String::new();
    for decl in &decls {
        write_decl(&mut out, decl).expect("write_decl should succeed");
    }

    assert_eq!(
        out,
        "declare void @initialize()\n\
         declare i8 @read_byte(i1, i16, i32, ptr)\n\
         declare i64 @0(i32, i64)\n"
    );
}

/// EXPECTED PASS
///
/// Prints a module with a declaration followed by a function, separated by a single
/// blank line.
#[test]
fn print_succ_decl_and_void_function() {
    let module = parse_ir(
        "declare void @init(i32, i64 %n)\n\
         define void @main() {\n\
           ret void\n\
         }",
    )
    .expect("module should parse");

    assert_eq!(
        print_module(&module),
        concat!(
            "declare void @init(i32, i64)\n",
            "\n",
            "define void @main() {\n",
            "  ret void\n",
            "}\n",
        )
    );
}

/// EXPECTED PASS
///
/// Multiple functions are separated by a single blank line.
#[test]
fn print_succ_multiple_functions() {
    let module = parse_ir(
        "define void @first() { ret void }\n\
         define i32 @second(i32 %x) { ret i32 %x }",
    )
    .expect("module should parse");

    assert_eq!(
        print_module(&module),
        concat!(
            "define void @first() {\n",
            "  ret void\n",
            "}\n",
            "\n",
            "define i32 @second(i32 %x) {\n",
            "  ret i32 %x\n",
            "}\n",
        )
    );
}

/// EXPECTED PASS
///
/// Prints every binary instruction opcode and modifier flag (`nuw`, `nsw`, `exact`,
/// `disjoint`). `nsw nuw` normalizes to `nuw nsw`.
#[test]
fn print_succ_binary_ops_and_flags() {
    let module = parse_ir(
        "define i32 @ops(i32 %a, i32 %b) {\n\
           %0 = add nuw nsw i32 %a, %b\n\
           %1 = sub nuw i32 %0, 1\n\
           %2 = mul nsw nuw i32 %1, %b\n\
           %3 = shl nsw i32 %2, 2\n\
           %4 = udiv exact i32 %3, 2\n\
           %5 = sdiv i32 %4, 2\n\
           %6 = lshr exact i32 %5, 1\n\
           %7 = ashr exact i32 %6, 1\n\
           %8 = urem i32 %7, 3\n\
           %9 = srem i32 %8, 3\n\
           %10 = and i32 %9, %a\n\
           %11 = or disjoint i32 %10, 4\n\
           %12 = xor i32 %11, %b\n\
           ret i32 %12\n\
         }",
    )
    .expect("ops function should parse");

    assert_eq!(
        print_module(&module),
        concat!(
            "define i32 @ops(i32 %a, i32 %b) {\n",
            "  %0 = add nuw nsw i32 %a, %b\n",
            "  %1 = sub nuw i32 %0, 1\n",
            "  %2 = mul nuw nsw i32 %1, %b\n",
            "  %3 = shl nsw i32 %2, 2\n",
            "  %4 = udiv exact i32 %3, 2\n",
            "  %5 = sdiv i32 %4, 2\n",
            "  %6 = lshr exact i32 %5, 1\n",
            "  %7 = ashr exact i32 %6, 1\n",
            "  %8 = urem i32 %7, 3\n",
            "  %9 = srem i32 %8, 3\n",
            "  %10 = and i32 %9, %a\n",
            "  %11 = or disjoint i32 %10, 4\n",
            "  %12 = xor i32 %11, %b\n",
            "  ret i32 %12\n",
            "}\n",
        )
    );
}

/// EXPECTED PASS
///
/// Prints `icmp` with and without `samesign`, covering condition codes and both operands.
#[test]
fn print_succ_icmp() {
    let module = parse_ir(
        "define i1 @cmp(i32 %a, i32 %b) {\n\
           %c0 = icmp eq i32 %a, %b\n\
           %c1 = icmp samesign slt i32 %a, 10\n\
           ret i1 %c1\n\
         }",
    )
    .expect("cmp function should parse");

    assert_eq!(
        print_module(&module),
        concat!(
            "define i1 @cmp(i32 %a, i32 %b) {\n",
            "  %c0 = icmp eq i32 %a, %b\n",
            "  %c1 = icmp samesign slt i32 %a, 10\n",
            "  ret i1 %c1\n",
            "}\n",
        )
    );
}

/// EXPECTED PASS
///
/// Prints labeled blocks, conditional branches, unconditional branches, and `phi` nodes
/// (including forward references to values defined in later blocks).
#[test]
fn print_succ_branches_and_phi() {
    let module = parse_ir(
        "define i32 @choose(i1 %cond, i32 %x, i32 %y) {\n\
         entry:\n\
           br i1 %cond, label %then, label %else\n\
         then:\n\
           br label %exit\n\
         else:\n\
           br label %exit\n\
         exit:\n\
           %res = phi i32 [ %x, %then ], [ %y, %else ]\n\
           ret i32 %res\n\
         }",
    )
    .expect("cfg function with phi should parse");

    assert_eq!(
        print_module(&module),
        concat!(
            "define i32 @choose(i1 %cond, i32 %x, i32 %y) {\n",
            "entry:\n",
            "  br i1 %cond, label %then, label %else\n",
            "then:\n",
            "  br label %exit\n",
            "else:\n",
            "  br label %exit\n",
            "exit:\n",
            "  %res = phi i32 [ %x, %then ], [ %y, %else ]\n",
            "  ret i32 %res\n",
            "}\n",
        )
    );
}

/// EXPECTED PASS
///
/// Prints `load` and `store` with and without `volatile` and `align`.
#[test]
fn print_succ_load_and_store() {
    let module = parse_ir(
        "define i32 @mem(ptr %p) {\n\
           %v0 = load i32, ptr %p\n\
           %v1 = load volatile i32, ptr %p, align 4\n\
           store i32 42, ptr %p\n\
           store volatile i32 %v1, ptr %p, align 8\n\
           ret i32 %v0\n\
         }",
    )
    .expect("mem function should parse");

    assert_eq!(
        print_module(&module),
        concat!(
            "define i32 @mem(ptr %p) {\n",
            "  %v0 = load i32, ptr %p\n",
            "  %v1 = load volatile i32, ptr %p, align 4\n",
            "  store i32 42, ptr %p\n",
            "  store volatile i32 %v1, ptr %p, align 8\n",
            "  ret i32 %v0\n",
            "}\n",
        )
    );
}

/// EXPECTED PASS
///
/// Prints `call` instructions for void, zero-arg, multi-arg, and external declared callees.
#[test]
fn print_succ_call() {
    let module = parse_ir(
        "declare void @tick()\n\
         define i32 @add_one(i32 %x) {\n\
           %r = add i32 %x, 1\n\
           ret i32 %r\n\
         }\n\
         define i32 @caller(i32 %n) {\n\
           call void @tick()\n\
           %res = call i32 @add_one(i32 %n)\n\
           ret i32 %res\n\
         }",
    )
    .expect("call module should parse");

    assert_eq!(
        print_module(&module),
        concat!(
            "declare void @tick()\n",
            "\n",
            "define i32 @add_one(i32 %x) {\n",
            "  %r = add i32 %x, 1\n",
            "  ret i32 %r\n",
            "}\n",
            "\n",
            "define i32 @caller(i32 %n) {\n",
            "  call void @tick()\n",
            "  %res = call i32 @add_one(i32 %n)\n",
            "  ret i32 %res\n",
            "}\n",
        )
    );
}

/// EXPECTED PASS
///
/// Prints IR constructed directly in Rust: non-zero `addrspace`, wide integer `i128`,
/// fallback `%v{id}` for unnamed values, and fallback `bb{id}` for unnamed non-entry blocks.
#[test]
fn print_succ_addrspace_and_fallbacks() {
    let mut value_types = HashMap::new();
    value_types.insert(ValueID(0), Type::Ptr { addrspace: 3 });
    value_types.insert(ValueID(1), Type::Int(128));
    value_types.insert(ValueID(2), Type::Int(128));

    let mut value_names = HashMap::new();
    value_names.insert(ValueID(0), Identifier::Named("p".into()));
    // Intentionally omit names for ValueID(1) and ValueID(2) to exercise `%v{id}` fallback.

    let func = Function {
        id: FunctionID(0),
        name: Identifier::Named("synth".into()),
        params: vec![ValueID(0), ValueID(1)],
        return_type: Type::Int(128),
        entry: BlockID(0),
        blocks: vec![
            BasicBlock {
                id: BlockID(0),
                name: None,
                phis: vec![],
                instructions: vec![],
                terminator: Terminator::Branch(BlockID(1)),
            },
            BasicBlock {
                id: BlockID(1),
                name: None,
                phis: vec![],
                instructions: vec![Instruction::Add(Add::add(
                    Operand::Value(ValueID(1)),
                    Operand::Constant {
                        ty: Type::Int(128),
                        value: 1,
                    },
                    ValueID(2),
                    Type::Int(128),
                    WrapFlags {
                        nuw: false,
                        nsw: false,
                    },
                ))],
                terminator: Terminator::Return(Some(Operand::Value(ValueID(2)))),
            },
        ],
        value_types,
        value_names,
    };

    let module = Module {
        declarations: vec![],
        functions: vec![func],
    };

    assert_eq!(
        print_module(&module),
        concat!(
            "define i128 @synth(ptr addrspace(3) %p, i128 %v1) {\n",
            "  br label %bb1\n",
            "bb1:\n",
            "  %v2 = add i128 %v1, 1\n",
            "  ret i128 %v2\n",
            "}\n",
        )
    );
}

/// EXPECTED PASS
///
/// Round-trips a module covering binary ops, flags, `icmp`, `load`, `store`, `phi`,
/// branches, and `call` through `parse -> print_module -> parse` and verifies structural
/// equality.
#[test]
fn print_succ_round_trip() {
    let src = "\
        declare void @notify(i32)\n\
        define i32 @worker(i1 %flag, ptr %p, i32 %x) {\n\
        entry:\n\
          %v = load volatile i32, ptr %p, align 4\n\
          %sum = add nuw nsw i32 %v, %x\n\
          %cmp = icmp samesign sgt i32 %sum, 0\n\
          br i1 %cmp, label %pos, label %neg\n\
        pos:\n\
          store i32 %sum, ptr %p, align 4\n\
          br label %exit\n\
        neg:\n\
          %zero = xor i32 %x, %x\n\
          br label %exit\n\
        exit:\n\
          %out = phi i32 [ %sum, %pos ], [ %zero, %neg ]\n\
          call void @notify(i32 %out)\n\
          ret i32 %out\n\
        }";

    let original = parse_ir(src).expect("original IR should parse");
    let printed = print_module(&original);
    let reparsed = parse_ir(&printed).expect("printed IR should re-parse");

    assert_eq!(reparsed, original);
}
