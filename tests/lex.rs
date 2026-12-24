//! LEXER TESTING
//!
//! This module tests the functionality of the LEXER.
//! Supposing we have a stream of tokens, we want to ensure that if this stream of tokens
//! corresponds to a semantically sound program in LLVM IR, that it is accepted. Otherwise,
//! we would like to report an error immediately and terminate the process. We would like
//! for the correct `LexError` variant to be reported.
mod common;

use common::file_read;
use ssa_rs::lex::{Identifier, LexError, Lexer, TokenKind};

/// EXPECTED PASS
///
/// Basic test with no function parameters.
///
/// File name: basic.ll
/// File contents:
/// ```ll
/// define void @main() {
///   ret void
/// }
/// ``
#[test]
fn lex_succ_basic_function() {
    let tokens = Lexer::new(&file_read("basic.ll"))
        .lex()
        .expect("basic.ll should lex");

    assert_eq!(
        tokens,
        vec![
            TokenKind::Define,
            TokenKind::Void,
            TokenKind::Global(Identifier::Named("main".to_string())),
            TokenKind::Lparen,
            TokenKind::Rparen,
            TokenKind::Lbrace,
            TokenKind::Ret,
            TokenKind::Void,
            TokenKind::Rbrace,
        ]
    );
}

/// EXPECTED PASS
///
/// Test of every variation of parameters of a function.
///
/// File name: decl.ll
/// File contents:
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
fn lex_succ_decls_and_functions() {
    let tokens = Lexer::new(&file_read("decl.ll"))
        .lex()
        .expect("decl.ll should lex");

    assert_eq!(
        tokens,
        vec![
            // declare void @initialize()
            TokenKind::Declare,
            TokenKind::Void,
            TokenKind::Global(Identifier::Named("initialize".to_string())),
            TokenKind::Lparen,
            TokenKind::Rparen,
            // declare i8 @read_byte(i1, i16, i32, i64)
            TokenKind::Declare,
            TokenKind::I8,
            TokenKind::Global(Identifier::Named("read_byte".to_string())),
            TokenKind::Lparen,
            TokenKind::I1,
            TokenKind::Comma,
            TokenKind::I16,
            TokenKind::Comma,
            TokenKind::I32,
            TokenKind::Comma,
            TokenKind::I64,
            TokenKind::Rparen,
            // declare i64 @0(i32 %count, i64 %offset)
            TokenKind::Declare,
            TokenKind::I64,
            TokenKind::Global(Identifier::Numbered(0)),
            TokenKind::Lparen,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("count".to_string())),
            TokenKind::Comma,
            TokenKind::I64,
            TokenKind::Local(Identifier::Named("offset".to_string())),
            TokenKind::Rparen,
            // define void @noop() { ret void }
            TokenKind::Define,
            TokenKind::Void,
            TokenKind::Global(Identifier::Named("noop".to_string())),
            TokenKind::Lparen,
            TokenKind::Rparen,
            TokenKind::Lbrace,
            TokenKind::Ret,
            TokenKind::Void,
            TokenKind::Rbrace,
            // define i16 @identity(i16 %0) { %res = add i16 %0, 0  ret i16 %res }
            TokenKind::Define,
            TokenKind::I16,
            TokenKind::Global(Identifier::Named("identity".to_string())),
            TokenKind::Lparen,
            TokenKind::I16,
            TokenKind::Local(Identifier::Numbered(0)),
            TokenKind::Rparen,
            TokenKind::Lbrace,
            TokenKind::Local(Identifier::Named("res".to_string())),
            TokenKind::Equal,
            TokenKind::Add,
            TokenKind::I16,
            TokenKind::Local(Identifier::Numbered(0)),
            TokenKind::Comma,
            TokenKind::IntegerLiteral("0".to_string()),
            TokenKind::Ret,
            TokenKind::I16,
            TokenKind::Local(Identifier::Named("res".to_string())),
            TokenKind::Rbrace,
        ]
    );
}

/// EXPECTED PASS
///
/// Tests binary instruction keywords and bitwise binary operation keywords.
///
/// File name: binary.ll
/// File contents:
/// ```ll
/// define void @binary_instructions(i32 %a, i32 %b) {
///  %1 = add i32 %a, %b
///   ; fadd
///   %2 = sub i32 %a, %b
///   ; fsub
///   %3 = mul i32 %a, %b
///   ; fmul
///   %4 = udiv i32 %a, %b
///   %5 = sdiv i32 %a, %b
///   ; fdiv
///   %6 = urem i32 %a, %b
///   %7 = srem i32 %a, %b
///   ; frem
///   ret void
/// }

/// define void @bitwise_binary_op(i32 %a, i32 %b) {
///   %1 = shl i32 %a, %b
///   %2 = lshr i32 %a, %b
///   %3 = ashr i32 %a, %b
///   %4 = and i32 %a, %b
///   %5 = or  i32 %a, %b
///   %6 = xor i32 %a, %b
///   ret void
/// }
/// ```
#[test]
fn lex_succ_binary_instr_and_bitwise_ops() {
    let tokens = Lexer::new(&file_read("binary.ll"))
        .lex()
        .expect("binary.ll should lex");

    assert_eq!(
        tokens,
        vec![
            TokenKind::Define,
            TokenKind::Void,
            TokenKind::Global(Identifier::Named("binary_instructions".to_string())),
            TokenKind::Lparen,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Rparen,
            TokenKind::Lbrace,

            TokenKind::Local(Identifier::Numbered(1)),
            TokenKind::Equal,
            TokenKind::Add,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            
            TokenKind::Local(Identifier::Numbered(2)),
            TokenKind::Equal,
            TokenKind::Sub,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            
            TokenKind::Local(Identifier::Numbered(3)),
            TokenKind::Equal,
            TokenKind::Mul,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),

            TokenKind::Local(Identifier::Numbered(4)),
            TokenKind::Equal,
            TokenKind::Udiv,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),

            TokenKind::Local(Identifier::Numbered(5)),
            TokenKind::Equal,
            TokenKind::Sdiv,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),

            TokenKind::Local(Identifier::Numbered(6)),
            TokenKind::Equal,
            TokenKind::Urem,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),

            TokenKind::Local(Identifier::Numbered(7)),
            TokenKind::Equal,
            TokenKind::Srem,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),

            TokenKind::Ret,
            TokenKind::Void,
            TokenKind::Rbrace,

            TokenKind::Define,
            TokenKind::Void,
            TokenKind::Global(Identifier::Named("bitwise_binary_op".to_string())),
            TokenKind::Lparen,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Rparen,
            TokenKind::Lbrace,

            TokenKind::Local(Identifier::Numbered(1)),
            TokenKind::Equal,
            TokenKind::Shl,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),

            TokenKind::Local(Identifier::Numbered(2)),
            TokenKind::Equal,
            TokenKind::Lshr,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),

            TokenKind::Local(Identifier::Numbered(3)),
            TokenKind::Equal,
            TokenKind::Ashr,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),

            TokenKind::Local(Identifier::Numbered(4)),
            TokenKind::Equal,
            TokenKind::And,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),

            TokenKind::Local(Identifier::Numbered(5)),
            TokenKind::Equal,
            TokenKind::Or,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),

            TokenKind::Local(Identifier::Numbered(6)),
            TokenKind::Equal,
            TokenKind::Xor,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),

            TokenKind::Ret,
            TokenKind::Void,
            TokenKind::Rbrace,
        ]
    );
}

/// EXPECTED PASS
///
/// Tests a basic instruction compare function.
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
fn lex_succ_icmp_instruction() {
    let tokens = Lexer::new(&file_read("icmp.ll"))
        .lex()
        .expect("icmp.ll should lex");

    assert_eq!(
        tokens,
        vec![
            TokenKind::Define,
            TokenKind::I1,
            TokenKind::Global(Identifier::Named("compare".to_string())),
            TokenKind::Lparen,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Rparen,
            TokenKind::Lbrace,
            TokenKind::Local(Identifier::Named("r".to_string())),
            TokenKind::Equal,
            TokenKind::ICmp,
            TokenKind::SameSign,
            TokenKind::SLT,
            TokenKind::I32,
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Ret,
            TokenKind::I1,
            TokenKind::Local(Identifier::Named("r".to_string())),
            TokenKind::Rbrace,
        ]
    );
}

/// EXPECTED PASS
///
/// Test for condition code lexing. NOT A TEST OF VALID SEMANTICS. THIS IS NOT
/// SEMANTICALLY CORRECT LLVM IR.
///
/// Input content:
/// ```ll
///   icmp samesign eq ne ugt uge ult ule sgt sge slt sle
/// ```
#[test]
fn lex_succ_icmp_condition_codes() {
    let tokens = Lexer::new("icmp samesign eq ne ugt uge ult ule sgt sge slt sle")
        .lex()
        .expect("icmp keywords should lex");

    assert_eq!(
        tokens,
        vec![
            TokenKind::ICmp,
            TokenKind::SameSign,
            TokenKind::Eq,
            TokenKind::Ne,
            TokenKind::UGT,
            TokenKind::UGE,
            TokenKind::ULT,
            TokenKind::ULE,
            TokenKind::SGT,
            TokenKind::SGE,
            TokenKind::SLT,
            TokenKind::SLE,
        ]
    );
}

/// EXPECTED FAIL
///
/// Fails on an unexpected token. Returns LexError::UnexpectedByte ('+')
///
/// File name: err_lex_byte.ll
/// File contents:
/// ```ll
/// ; Lexing error (Unexpected byte, +)
/// define void @f() {
///   %x = add i32 1 + 2
///   ret void
/// }
/// ```
#[test]
fn lex_err_unexpected_byte() {
    let err = Lexer::new(&file_read("err_lex_byte.ll"))
        .lex()
        .expect_err("`+` should not lex");
    assert!(matches!(err, LexError::UnexpectedByte { .. }));
}

/// EXPECTED FAIL
///
/// Fails on an unexpected token. Returns LexError::InvalidIdentifier (quoted IDs.)
///
/// File name: err_lex_ident.ll
/// File contents:
/// ```ll
/// ; Lexing error (Invalid identifier, name with quotes "bad")
/// define void @f() {
///   %"bad" = add i32 1, 2
///   ret void
/// }
/// ```
#[test]
fn lex_err_quoted_identifier() {
    let err = Lexer::new(&file_read("err_lex_ident.ll"))
        .lex()
        .expect_err("quoted identifier should not lex");
    assert!(matches!(err, LexError::InvalidIdentifier { .. }));
}

/// EXPECTED FAIL
///
/// Fails on an unsupported integer literal (mixes numbers and letters). Returns
/// LexError::InvalidNumber.
///
/// File name: err_lex_num.ll
/// File contents:
/// ```ll
/// ; Lexing error (Invalid number, master chief is a pretty cool guy)
/// define i32 @f() {
///   ret i32 117halo
/// }
/// ```
#[test]
fn lex_err_malformed_number() {
    let err = Lexer::new(&file_read("err_lex_num.ll"))
        .lex()
        .expect_err("`117halo` should not lex");
    assert!(matches!(err, LexError::InvalidNumber { .. }));
}
