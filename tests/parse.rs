//! PARSER TESTING
//!
//! This module tests the functionality of the PARSER.
//!
//! Supposing we have a succesfully lexed file, test to ensure that the construction of modules
//! is done correctly. If the token stream corresponds to a malformed program, then reject
//! with the appropriate error.

mod common;

use common::{file_read, parse_ir};
use ssa_rs::instructions::{Add, Cond, ICmp, Instruction, Or, Sdiv, WrapFlags};
use ssa_rs::lex::Identifier;
use ssa_rs::parse::ParseError;
use ssa_rs::ssa::{BlockID, Operand, Terminator, ValueID};
use ssa_rs::types::Type;

/// EXPECTED PASS
///
/// Declare one funuction and define another. We should have a module with one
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
        Instruction::Add(Add::add(
            Operand::Value(ValueID(0)),
            Operand::Constant {
                ty: Type::Int(16),
                value: 0
            },
            ValueID(1),
            Type::Int(16),
            WrapFlags {
                nuw: false,
                nsw: false
            },
        ))
    );
    assert_eq!(
        identity.blocks[0].terminator,
        Terminator::Return(Some(Operand::Value(ValueID(1))))
    );
}

/// EXPECTED PASS
///
/// Test flags on binary instructions.
/// Input:
/// ```ll
/// define i32 @ops(i32 %a, i32 @b) {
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
        Instruction::Add(Add::add(
            Operand::Value(ValueID(0)),
            Operand::Value(ValueID(1)),
            ValueID(2),
            Type::Int(32),
            WrapFlags {
                nuw: true,
                nsw: true
            },
        ))
    );
    assert_eq!(
        block.instructions[2],
        Instruction::Sdiv(Sdiv::sdiv(
            Operand::Value(ValueID(3)),
            Operand::Constant {
                ty: Type::Int(32),
                value: 2
            },
            ValueID(4),
            Type::Int(32),
            true,
        ))
    );
    assert_eq!(
        block.instructions[3],
        Instruction::Or(Or::or(
            Operand::Value(ValueID(4)),
            Operand::Constant {
                ty: Type::Int(32),
                value: 4
            },
            ValueID(5),
            Type::Int(32),
            true,
        ))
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
        Instruction::ICmp(ICmp::icmp(
            Operand::Value(ValueID(0)),
            Operand::Value(ValueID(1)),
            ValueID(2),
            Type::Int(32),
            Cond::SLT,
            true,
        ))
    );
    assert_eq!(
        block.terminator,
        Terminator::Return(Some(Operand::Value(ValueID(2))))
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
/// define void #f() {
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
