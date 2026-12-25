//! PARSER TESTING
//!
//! This module tests the functionality of the PARSER.
//!
//! Supposing we have a successfully lexed file, test to ensure that the construction of modules
//! is done correctly. If the token stream corresponds to a malformed program, then reject
//! with the appropriate error.

mod common;

use common::{file_read, parse_ir};
use ssa_rs::instructions::{
    BinOp, BinOpFlags, Binary, Call, Cond, ICmp, Instruction, Load, Phi, Store, WrapFlags,
};
use ssa_rs::lex::Identifier;
use ssa_rs::parse::ParseError;
use ssa_rs::ssa::{BlockID, FunctionID, Operand, Terminator, ValueID};
use ssa_rs::types::Type;

/// EXPECTED PASS
///
/// Declare one function and define another. We should have a module with one
/// declaration and one function.
///
/// Input:
/// ```ll
/// declare void @init(i32, i64 %n)
///
/// define void @main() {
///   ret void
/// }
/// ```
#[test]
fn parse_succ_decl_and_noparam_func() {
    let module = parse_ir(
        "declare void @init(i32, i64 %n)\n\
         define void @main() {\n\
           ret void\n\
         }",
    )
    .expect("module should parse");

    assert_eq!(module.declarations.len(), 1);
    assert_eq!(
        module.declarations[0].name,
        Identifier::Named("init".into())
    );
    assert_eq!(module.declarations[0].params, vec![Type::Int(32), Type::Int(64)]);
    assert_eq!(module.declarations[0].return_type, Type::Void);

    assert_eq!(module.functions.len(), 1);
    let f = &module.functions[0];
    assert_eq!(f.name, Identifier::Named("main".into()));
    assert_eq!(f.blocks.len(), 1);
    assert_eq!(f.blocks[0].name, None);
    assert_eq!(f.blocks[0].terminator, Terminator::Return(None));
}

/// EXPECTED PASS
///
/// Test the following configurations of declarations and definitions:
/// + Declaration, no parameters
/// + Declaration, unnamed parameters
/// + Declaration, named parameters
/// + Definition, void type
/// + Definition, nonvoid type
///
/// File name: decl.ll
/// File content:
/// ```ll
/// declare void @initialize()               ; empty param
/// declare i8 @read_byte(i1, i16, i32, i64) ; unnamed param
/// declare i64 @0(i32 %count, i64 %offset)  ; named param
///
/// ; ret statement with void type
/// define void @noop() {
///   ret void
/// }
///
/// ; ret statement with nonvoid type
/// define i16 @identity(i16 %0) {
///   %res = add i16 %0, 0
///   ret i16 %res
/// }
/// ```
#[test]
fn parse_succ_decl_all_param_styles() {
    let module = parse_ir(&file_read("decl.ll")).expect("decl.ll should parse");

    assert_eq!(module.declarations.len(), 3);
    assert_eq!(
        module.declarations[0].name,
        Identifier::Named("initialize".into())
    );
    assert!(module.declarations[0].params.is_empty());
    assert_eq!(module.declarations[0].return_type, Type::Void);

    assert_eq!(
        module.declarations[1].name,
        Identifier::Named("read_byte".into())
    );
    assert_eq!(
        module.declarations[1].params,
        vec![Type::Int(1), Type::Int(16), Type::Int(32), Type::Int(64)]
    );
    assert_eq!(module.declarations[1].return_type, Type::Int(8));

    assert_eq!(module.declarations[2].name, Identifier::Numbered(0));
    assert_eq!(module.declarations[2].params, vec![Type::Int(32), Type::Int(64)]);
    assert_eq!(module.declarations[2].return_type, Type::Int(64));

    assert_eq!(module.functions.len(), 2);
    assert_eq!(module.functions[0].name, Identifier::Named("noop".into()));
    assert_eq!(
        module.functions[0].blocks[0].terminator,
        Terminator::Return(None)
    );

    let identity = &module.functions[1];
    assert_eq!(identity.name, Identifier::Named("identity".into()));
    assert_eq!(
        identity.blocks[0].instructions[0],
        Instruction::Binary(Binary {
            op: BinOp::Add,
            lhs: Operand::Value(ValueID(0)),
            rhs: Operand::Constant {
                ty: Type::Int(16),
                value: 0,
            },
            dest: ValueID(1),
            ty: Type::Int(16),
            flags: BinOpFlags::None,
        })
    );
    assert_eq!(
        identity.blocks[0].terminator,
        Terminator::Return(Some(Operand::Value(ValueID(1))))
    );
}

/// EXPECTED PASS
///
/// Test flags on binary instructions.
///
/// Input:
/// ```ll
/// define i32 @ops(i32 %a, i32 %b) {
///   %0 = add nuw nsw i32 %a, %b
///   %1 = sub nsw nuw i32 %0, 1
///   %2 = sdiv exact i32 %1, 2
///   %3 = or disjoint i32 %2, 4
///   %4 = and i32 %3, %a
///   ret i32 %4
/// }
/// ```
#[test]
fn parse_succ_binop_flags() {
    let module = parse_ir(
        "define i32 @ops(i32 %a, i32 %b) {\n\
           %0 = add nuw nsw i32 %a, %b\n\
           %1 = sub nsw nuw i32 %0, 1\n\
           %2 = sdiv exact i32 %1, 2\n\
           %3 = or disjoint i32 %2, 4\n\
           %4 = and i32 %3, %a\n\
           ret i32 %4\n\
         }",
    )
    .expect("ops function should parse");

    let block = &module.functions[0].blocks[0];
    assert_eq!(block.instructions.len(), 5);
    assert_eq!(
        block.instructions[0],
        Instruction::Binary(Binary {
            op: BinOp::Add,
            lhs: Operand::Value(ValueID(0)),
            rhs: Operand::Value(ValueID(1)),
            dest: ValueID(2),
            ty: Type::Int(32),
            flags: BinOpFlags::Wrap(WrapFlags {
                nuw: true,
                nsw: true,
            }),
        })
    );
    assert_eq!(
        block.instructions[2],
        Instruction::Binary(Binary {
            op: BinOp::Sdiv,
            lhs: Operand::Value(ValueID(3)),
            rhs: Operand::Constant {
                ty: Type::Int(32),
                value: 2,
            },
            dest: ValueID(4),
            ty: Type::Int(32),
            flags: BinOpFlags::Exact,
        })
    );
    assert_eq!(
        block.instructions[3],
        Instruction::Binary(Binary {
            op: BinOp::Or,
            lhs: Operand::Value(ValueID(4)),
            rhs: Operand::Constant {
                ty: Type::Int(32),
                value: 4,
            },
            dest: ValueID(5),
            ty: Type::Int(32),
            flags: BinOpFlags::Disjoint,
        })
    );
    assert_eq!(
        block.terminator,
        Terminator::Return(Some(Operand::Value(ValueID(6))))
    );
}

/// EXPECTED PASS
///
/// Should parse into four blocks linked together successfully.
///
/// Input:
/// ```ll
/// define i32 @choose(i1 %cond, i32 %x, i32 %y) {
/// entry:
///   br i1 %cond, label %then, label %1
/// then:
///   ret i32 %x
/// 1:
///   br label %exit
/// exit:
///   ret i32 %y
/// }
/// ```
#[test]
fn parse_succ_branches_and_labeled_blocks() {
    let module = parse_ir(
        "define i32 @choose(i1 %cond, i32 %x, i32 %y) {\n\
         entry:\n\
           br i1 %cond, label %then, label %1\n\
         then:\n\
           ret i32 %x\n\
         1:\n\
           br label %exit\n\
         exit:\n\
           ret i32 %y\n\
         }",
    )
    .expect("cfg function should parse");

    let f = &module.functions[0];
    assert_eq!(f.blocks.len(), 4);
    assert_eq!(f.entry, BlockID(0));
    assert_eq!(
        f.blocks[0].terminator,
        Terminator::ConditionalBranch {
            condition: Operand::Value(ValueID(0)),
            then_block: BlockID(1),
            else_block: BlockID(2),
        }
    );
    assert_eq!(f.blocks[2].name.as_deref(), Some("1"));
    assert_eq!(f.blocks[2].terminator, Terminator::Branch(BlockID(3)));
}

/// EXPECTED PASS
///
/// Parse through an ICmp example.
///
/// File name: icmp.ll
/// File contents:
/// ```ll
/// define i1 @compare(i32 %a, i32 %b) {
///   %r = icmp samesign slt i32 %a, %b
///   ret i1 %r
/// }
/// ```
#[test]
fn parse_succ_icmp_with_samesign_and_cond() {
    let module = parse_ir(&file_read("icmp.ll")).expect("icmp.ll should parse");

    let block = &module.functions[0].blocks[0];
    assert_eq!(
        block.instructions[0],
        Instruction::ICmp(ICmp {
            lhs: Operand::Value(ValueID(0)),
            rhs: Operand::Value(ValueID(1)),
            dest: ValueID(2),
            ty: Type::Int(32),
            cond: Cond::SLT,
            samesign: true,
        })
    );
    assert_eq!(
        block.terminator,
        Terminator::Return(Some(Operand::Value(ValueID(2))))
    );
}


/// EXPECTED PASS
///
/// Parses phi loop that looks forward to not yet realized identifier.
///
/// Input:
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
/// ```
#[test]
fn parse_succ_phi_with_forward_value() {
    let module = parse_ir(
        "define i32 @sum(i32 %n) {\n\
         entry:\n\
           br label %loop\n\
         loop:\n\
           %i = phi i32 [ 0, %entry ], [ %next, %loop ]\n\
           %next = add i32 %i, 1\n\
           %done = icmp eq i32 %next, %n\n\
           br i1 %done, label %exit, label %loop\n\
         exit:\n\
           ret i32 %next\n\
         }",
    )
    .expect("phi loop should parse");

    let loop_block = &module.functions[0].blocks[1];
    assert_eq!(loop_block.phis.len(), 1);
    assert_eq!(
        loop_block.phis[0],
        Instruction::Phi(Phi {
            dest: ValueID(1),
            ty: Type::Int(32),
            incoming: vec![
                (
                    Operand::Constant {
                        ty: Type::Int(32),
                        value: 0,
                    },
                    BlockID(0),
                ),
                (Operand::Value(ValueID(2)), BlockID(1)),
            ],
        })
    );
}


/// EXPECTED FAIL
///
/// Skips condition code for `icmp`, expects there to be an expression of type `i1`
/// but finds token `i32`  instead. Returns `ParseError::UnexpectedToken`.
///
/// Input:
/// ```ll
/// define i1 @f(i32 %a) {
///   %r = icmp i32 %a, 1
///   ret i1 %r
/// }
/// ```
#[test]
fn parse_err_icmp_missing_condition_code() {
    let result = parse_ir("define i1 @f(i32 %a) { %r = icmp i32 %a, 1 ret i1 %r }");
    assert_eq!(
        result,
        Err(ParseError::UnexpectedToken {
            position: 11,
            expected: "condition code",
            found: "IntType(32)".into(),
        })
    );
}

/// EXPECTED FAIL
///
/// It is a semantic error to define two globals with the same name. Returns `ParseError::Semantic`.
///
/// Input:
/// ```ll
/// define void @f() {
///   ret void
/// }
///
/// define void @f() {
///   ret void
/// }
/// ```
#[test]
fn parse_err_duplicate_global_name() {
    let result = parse_ir("define void @f() { ret void } define void @f() { ret void }");
    assert!(matches!(
        result,
        Err(ParseError::Semantic { position: 9, .. })
    ));
}

/// EXPECTED FAIL
///
/// It is a semantic error to break to a block that is not defined in the function.
/// Returns `ParseError::Semantic`.
///
/// Input:
/// ```ll
/// define void @f() {
///   br label %missing
/// }
/// ```
#[test]
fn parse_err_undefined_branch_target() {
    let result = parse_ir("define void @f() { br label %missing }");
    assert!(matches!(
        result,
        Err(ParseError::Semantic { position: 8, .. })
    ));
}

/// EXPECTED FAIL
///
/// It is a semantic error to `ret void` a function whose return type is defined as `i32`.
/// Returns `ParseError::Semantic`.
///
/// Input:
/// ```ll
/// define i32 @f() { ret void }
/// ```
#[test]
fn parse_err_return_type_mismatch() {
    let result = parse_ir("define i32 @f() { ret void }");
    assert!(matches!(
        result,
        Err(ParseError::Semantic { position: 7, .. })
    ));
}

/// EXPECTED FAIL
///
/// Mismatch between the type of argument to `add` and the result type expected. Returns
/// `ParseError::Semantic`.
///
/// Input:
/// ```ll
/// define i32 @f(i64 %x) {
///   %y = add i32 %x, 1
///   ret i32 %y
/// }
/// ```
#[test]
fn parse_err_operand_type_mismatch() {
    let result = parse_ir("define i32 @f(i64 %x) { %y = add i32 %x, 1 ret i32 %y }");
    assert!(matches!(
        result,
        Err(ParseError::Semantic { position: 12, .. })
    ));
}

/// EXPECTED FAIL
///
/// Function never closes its brackets. Returns `ParseError::UnexpectedToken`.
///
/// Input:
/// ```ll
/// define void @f() { ret void
/// ```
#[test]
fn parse_err_unterminated_block() {
    let result = parse_ir("define void @f() { ret void");
    assert_eq!(
        result,
        Err(ParseError::UnexpectedToken {
            position: 8,
            expected: "'}'",
            found: "end of input".into(),
        })
    );
}

/// EXPECTED FAIL
///
/// Repeated token "no unsigned wrap" is not allowed in LLVM IR, because nuw expects either
/// nsw or an integer type. Anything else is an unexpected token. Returns
/// `ParseError::UnexpectedToken`.
///
/// File name: err_parse_token.ll
/// File content:
/// ```ll
/// define i32 @f() {
///   %x = add nuw nuw i32 1, 2 ; two nuws is bad nuws
///   ret i32 %x
/// }
/// ```
#[test]
fn parse_err_duplicate_wrap_flag() {
    let result = parse_ir(&file_read("err_parse_token.ll"));
    assert_eq!(
        result,
        Err(ParseError::UnexpectedToken {
            position: 10,
            expected: "integer type",
            found: "Nuw".into(),
        })
    );
}



/// EXPECTED FAIL
///
/// Reject phi nodes in the entry block.
/// Reject phi nodes that come after other non-phi nodes in a basic block.
///
/// Input:
/// ```ll
/// define i32 @f() {
/// entry:
///   %x = phi i32 [ 0, %entry ]
///   ret i32 %x
/// }
///
/// define i32 @f() {
/// entry:
///   br label %next
/// next:
///   %a = add i32 1, 2
///   %b = phi i32 [ %a, %entry ]
///   ret i32 %b
/// }
/// ```
#[test]
fn parse_err_phi_placement() {
    let in_entry = parse_ir(
        "define i32 @f() {\n\
         entry:\n\
           %x = phi i32 [ 0, %entry ]\n\
           ret i32 %x\n\
         }",
    );
    assert!(matches!(in_entry, Err(ParseError::Semantic { .. })));

    let after_inst = parse_ir(
        "define i32 @f() {\n\
         entry:\n\
           br label %next\n\
         next:\n\
           %a = add i32 1, 2\n\
           %b = phi i32 [ %a, %entry ]\n\
           ret i32 %b\n\
         }",
    );
    assert!(matches!(after_inst, Err(ParseError::Semantic { .. })));
}

/// EXPECTED PASS
///
/// Parse `store` and `load` with `volatile` and `align` modifiers.
///
/// Input:
/// ```ll
/// define i32 @rw(ptr %p) {
///   store volatile i32 7, ptr %p, align 4
///   %v = load i32, ptr %p, align 4
///   ret i32 %v
/// }
/// ```
#[test]
fn parse_succ_load_and_store() {
    let module = parse_ir(
        "define i32 @rw(ptr %p) {\n\
           store volatile i32 7, ptr %p, align 4\n\
           %v = load i32, ptr %p, align 4\n\
           ret i32 %v\n\
         }",
    )
    .expect("load/store should parse");

    let block = &module.functions[0].blocks[0];
    assert_eq!(
        block.instructions,
        vec![
            Instruction::Store(Store {
                ty: Type::Int(32),
                value: Operand::Constant {
                    ty: Type::Int(32),
                    value: 7,
                },
                ptr: Operand::Value(ValueID(0)),
                volatile: true,
                align: Some(4),
            }),
            Instruction::Load(Load {
                dest: ValueID(1),
                ty: Type::Int(32),
                ptr: Operand::Value(ValueID(0)),
                volatile: false,
                align: Some(4),
            }),
        ]
    );
}

/// EXPECTED PASS
///
/// Parse `call`, target forward-defined void function,
/// target a declared intrinsic (for the purposes of stress testing),
/// target a forward-defined helper that returns a value.
///
/// Input:
/// ```ll
/// declare i32 @llvm.smax.i32(i32, i32)
/// define i32 @caller(i32 %a, i32 %b) {
///   call void @side_effect()
///   %m = call i32 @llvm.smax.i32(i32 %a, i32 %b)
///   %r = call i32 @helper(i32 %m)
///   ret i32 %r
/// }
/// define void @side_effect() { ret void }
/// define i32 @helper(i32 %x) { ret i32 %x }
/// ```
#[test]
fn parse_succ_call_forward_void_and_intrinsic() {
    let module = parse_ir(
        "declare i32 @llvm.smax.i32(i32, i32)\n\
         define i32 @caller(i32 %a, i32 %b) {\n\
           call void @side_effect()\n\
           %m = call i32 @llvm.smax.i32(i32 %a, i32 %b)\n\
           %r = call i32 @helper(i32 %m)\n\
           ret i32 %r\n\
         }\n\
         define void @side_effect() { ret void }\n\
         define i32 @helper(i32 %x) { ret i32 %x }",
    )
    .expect("calls should parse");

    let instrs = &module.functions[0].blocks[0].instructions;
    assert_eq!(
        instrs[0],
        Instruction::Call(Call {
            dest: None,
            callee: FunctionID(2),
            return_type: Type::Void,
            args: vec![],
        })
    );
    assert_eq!(
        instrs[1],
        Instruction::Call(Call {
            dest: Some(ValueID(2)),
            callee: FunctionID(0),
            return_type: Type::Int(32),
            args: vec![
                (Type::Int(32), Operand::Value(ValueID(0))),
                (Type::Int(32), Operand::Value(ValueID(1))),
            ],
        })
    );
    assert_eq!(
        instrs[2],
        Instruction::Call(Call {
            dest: Some(ValueID(3)),
            callee: FunctionID(3),
            return_type: Type::Int(32),
            args: vec![(Type::Int(32), Operand::Value(ValueID(2)))],
        })
    );
}

/// EXPECTED FAIL
///
/// Reject assigning the result of a function that returns type void.
/// Reject passing arguments whose types don't match.
/// Reject using integer literals as pointer operands.
/// Return `ParseError::Semantic`.
///
/// Input:
/// ```ll
/// declare void @noop()
/// define void @f() { %x = call void @noop() ret void }
///
/// declare i32 @g(i64)
/// define i32 @f(i32 %x) { %r = call i32 @g(i32 %x) ret i32 %r }
///
/// define void @f() { store i32 1, ptr 42 ret void }
/// ```
#[test]
fn parse_err_call_and_ptr_semantics() {
    let void_assign = parse_ir(
        "declare void @noop()\n\
         define void @f() { %x = call void @noop() ret void }",
    );
    assert!(matches!(void_assign, Err(ParseError::Semantic { .. })));

    let bad_arg_ty = parse_ir(
        "declare i32 @g(i64)\n\
         define i32 @f(i32 %x) { %r = call i32 @g(i32 %x) ret i32 %r }",
    );
    assert!(matches!(bad_arg_ty, Err(ParseError::Semantic { .. })));

    let int_as_ptr = parse_ir("define void @f() { store i32 1, ptr 42 ret void }");
    assert!(matches!(int_as_ptr, Err(ParseError::Semantic { .. })));
}
