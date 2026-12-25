//! LEXER TESTING
//!
//! This module tests the functionality of the LEXER.
//! Supposing we have a stream of tokens, we want to ensure that if this stream of tokens
//! corresponds to a semantically sound program in LLVM IR, that it is accepted. Otherwise,
//! we would like to report an error immediately and terminate the process. We would like
//! for the correct `LexError` variant to be reported.
mod common;

use common::file_read;
use ssa_rs::instructions::{BinOp, Cond};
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
            TokenKind::IntType(8),
            TokenKind::Global(Identifier::Named("read_byte".to_string())),
            TokenKind::Lparen,
            TokenKind::IntType(1),
            TokenKind::Comma,
            TokenKind::IntType(16),
            TokenKind::Comma,
            TokenKind::IntType(32),
            TokenKind::Comma,
            TokenKind::IntType(64),
            TokenKind::Rparen,
            // declare i64 @0(i32 %count, i64 %offset)
            TokenKind::Declare,
            TokenKind::IntType(64),
            TokenKind::Global(Identifier::Numbered(0)),
            TokenKind::Lparen,
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("count".to_string())),
            TokenKind::Comma,
            TokenKind::IntType(64),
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
            TokenKind::IntType(16),
            TokenKind::Global(Identifier::Named("identity".to_string())),
            TokenKind::Lparen,
            TokenKind::IntType(16),
            TokenKind::Local(Identifier::Numbered(0)),
            TokenKind::Rparen,
            TokenKind::Lbrace,
            TokenKind::Local(Identifier::Named("res".to_string())),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::Add),
            TokenKind::IntType(16),
            TokenKind::Local(Identifier::Numbered(0)),
            TokenKind::Comma,
            TokenKind::IntegerLiteral("0".to_string()),
            TokenKind::Ret,
            TokenKind::IntType(16),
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
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Rparen,
            TokenKind::Lbrace,
            TokenKind::Local(Identifier::Numbered(1)),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::Add),
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Local(Identifier::Numbered(2)),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::Sub),
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Local(Identifier::Numbered(3)),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::Mul),
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Local(Identifier::Numbered(4)),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::Udiv),
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Local(Identifier::Numbered(5)),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::Sdiv),
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Local(Identifier::Numbered(6)),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::Urem),
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Local(Identifier::Numbered(7)),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::Srem),
            TokenKind::IntType(32),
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
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Rparen,
            TokenKind::Lbrace,
            TokenKind::Local(Identifier::Numbered(1)),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::Shl),
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Local(Identifier::Numbered(2)),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::Lshr),
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Local(Identifier::Numbered(3)),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::Ashr),
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Local(Identifier::Numbered(4)),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::And),
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Local(Identifier::Numbered(5)),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::Or),
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Local(Identifier::Numbered(6)),
            TokenKind::Equal,
            TokenKind::BinOp(BinOp::Xor),
            TokenKind::IntType(32),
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
            TokenKind::IntType(1),
            TokenKind::Global(Identifier::Named("compare".to_string())),
            TokenKind::Lparen,
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Rparen,
            TokenKind::Lbrace,
            TokenKind::Local(Identifier::Named("r".to_string())),
            TokenKind::Equal,
            TokenKind::ICmp,
            TokenKind::SameSign,
            TokenKind::Cond(Cond::SLT),
            TokenKind::IntType(32),
            TokenKind::Local(Identifier::Named("a".to_string())),
            TokenKind::Comma,
            TokenKind::Local(Identifier::Named("b".to_string())),
            TokenKind::Ret,
            TokenKind::IntType(1),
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
            TokenKind::Cond(Cond::Eq),
            TokenKind::Cond(Cond::Ne),
            TokenKind::Cond(Cond::UGT),
            TokenKind::Cond(Cond::UGE),
            TokenKind::Cond(Cond::ULT),
            TokenKind::Cond(Cond::ULE),
            TokenKind::Cond(Cond::SGT),
            TokenKind::Cond(Cond::SGE),
            TokenKind::Cond(Cond::SLT),
            TokenKind::Cond(Cond::SLE),
        ]
    );
}

/// EXPECTED PASS
///
/// Test for binary instruction modifier keywords. NOT A TEST OF VALID SEMANTICS.
/// THIS IS NOT SEMANTICALLY CORRECT LLVM IR.
///
/// Input content:
/// ```ll
///   nuw nsw exact disjoint
/// ```
#[test]
fn lex_succ_binary_modifiers() {
    let tokens = Lexer::new("nuw nsw exact disjoint")
        .lex()
        .expect("binary modifier keywords should lex");

    assert_eq!(
        tokens,
        vec![
            TokenKind::Nuw,
            TokenKind::Nsw,
            TokenKind::Exact,
            TokenKind::Disjoint,
        ]
    );
}

/// EXPECTED PASS
///
/// Tests `br`, `label`, `LabelName`, and `Colon` tokens across labeled basic blocks.
///
/// Input content:
/// ```ll
/// define void @branch(i1 %cond) {
/// entry:
///   br i1 %cond, label %then, label %else
/// then:
///   br label %else
/// else:
///   ret void
/// }
/// ```
#[test]
fn lex_succ_branches_and_labels() {
    let tokens = Lexer::new(
        "define void @branch(i1 %cond) {\n\
         entry:\n\
           br i1 %cond, label %then, label %else\n\
         then:\n\
           br label %else\n\
         else:\n\
           ret void\n\
         }",
    )
    .lex()
    .expect("branches and labels should lex");

    assert_eq!(
        tokens,
        vec![
            TokenKind::Define,
            TokenKind::Void,
            TokenKind::Global(Identifier::Named("branch".to_string())),
            TokenKind::Lparen,
            TokenKind::IntType(1),
            TokenKind::Local(Identifier::Named("cond".to_string())),
            TokenKind::Rparen,
            TokenKind::Lbrace,
            TokenKind::LabelName("entry".to_string()),
            TokenKind::Colon,
            TokenKind::Br,
            TokenKind::IntType(1),
            TokenKind::Local(Identifier::Named("cond".to_string())),
            TokenKind::Comma,
            TokenKind::Label,
            TokenKind::Local(Identifier::Named("then".to_string())),
            TokenKind::Comma,
            TokenKind::Label,
            TokenKind::Local(Identifier::Named("else".to_string())),
            TokenKind::LabelName("then".to_string()),
            TokenKind::Colon,
            TokenKind::Br,
            TokenKind::Label,
            TokenKind::Local(Identifier::Named("else".to_string())),
            TokenKind::LabelName("else".to_string()),
            TokenKind::Colon,
            TokenKind::Ret,
            TokenKind::Void,
            TokenKind::Rbrace,
        ]
    );
}

/// EXPECTED PASS
///
/// Tests positive, zero, and negative decimal integer literals. NOT A TEST OF VALID
/// SEMANTICS. THIS IS NOT SEMANTICALLY CORRECT LLVM IR.
///
/// Input content:
/// ```ll
///   0 42 -1 -9223372036854775808
/// ```
#[test]
fn lex_succ_integer_literals() {
    let tokens = Lexer::new("0 42 -1 -9223372036854775808")
        .lex()
        .expect("decimal integer literals should lex");

    assert_eq!(
        tokens,
        vec![
            TokenKind::IntegerLiteral("0".to_string()),
            TokenKind::IntegerLiteral("42".to_string()),
            TokenKind::IntegerLiteral("-1".to_string()),
            TokenKind::IntegerLiteral("-9223372036854775808".to_string()),
        ]
    );
}

/// EXPECTED PASS
///
/// Tests identifier punctuation (`_`, `.`, `$`, `-`), numbered identifiers, and a
/// label beginning with `_`. NOT A TEST OF VALID SEMANTICS.
///
/// Input content:
/// ```ll
///   @foo.bar %a-b$c_1 %0 @42 _start:
/// ```
#[test]
fn lex_succ_identifier_punctuation() {
    let tokens = Lexer::new("@foo.bar %a-b$c_1 %0 @42 _start:")
        .lex()
        .expect("identifiers with punctuation should lex");

    assert_eq!(
        tokens,
        vec![
            TokenKind::Global(Identifier::Named("foo.bar".to_string())),
            TokenKind::Local(Identifier::Named("a-b$c_1".to_string())),
            TokenKind::Local(Identifier::Numbered(0)),
            TokenKind::Global(Identifier::Numbered(42)),
            TokenKind::LabelName("_start".to_string()),
            TokenKind::Colon,
        ]
    );
}

/// EXPECTED PASS
///
/// Tests skipping spaces, tabs, CRLF line endings, and comments (including a comment
/// at EOF without a trailing newline).
///
/// Input content:
/// ```ll
///   ; leading comment\r\n
///   \tdefine\tvoid\t@main() {\r\n
///     ret void } ; eof
/// ```
#[test]
fn lex_succ_comments_and_whitespace() {
    let tokens = Lexer::new("; leading comment\r\n\tdefine\tvoid\t@main() {\r\n  ret void } ; eof")
        .lex()
        .expect("comments and whitespace should be skipped");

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
/// A comment-only input should have no token stream.
///
/// Input content:
/// ```ll
///   ; nothing here
/// ```
#[test]
fn lex_succ_empty_input() {
    let tokens = Lexer::new(" \t\r\n; nothing here")
        .lex()
        .expect("comment-only input should lex");

    assert_eq!(tokens, vec![]);
}

/// EXPECTED FAIL
///
/// Fails on an unrecognized keyword (`foo` is not in the lexer's keyword table).
/// Returns LexError::UnknownWord.
///
/// Input content:
/// ```ll
/// define i32 @f() { %x = foo i32 }
/// ```
#[test]
fn lex_err_unknown_word() {
    let err = Lexer::new("define i32 @f() { %x = foo i32 }")
        .lex()
        .expect_err("`foo` should not lex");
    assert!(matches!(err, LexError::UnknownWord { ref word, offset: 23 } if word == "foo"));
}

/// EXPECTED FAIL
///
/// Should not be able to lex nameless sigils.
/// Returns LexError::InvalidIdentifier.
///
/// Input content:
/// ```ll
/// define void @f() {
///   % = add i32 1, 2
/// }
/// ```
#[test]
fn lex_err_bare_sigil() {
    let err = Lexer::new("define void @f() { % = add i32 1, 2 }")
        .lex()
        .expect_err("Nameless `%` should not lex");
    assert!(matches!(
        err,
        LexError::InvalidIdentifier {
            offset: 19,
            message: "Expected a name or number after the sigil.",
        }
    ));
}

/// EXPECTED FAIL
///
/// Fails on a numbered identifier containing non-digit characters (`%1a`).
/// Returns LexError::InvalidIdentifier.
///
/// Input content:
/// ```ll
/// define void @f() {
///   %1a = add i32 1, 2
/// }
/// ```
#[test]
fn lex_err_mixed_numbered_identifier() {
    let err = Lexer::new("define void @f() { %1a = add i32 1, 2 }")
        .lex()
        .expect_err("`%1a` should not lex");
    assert!(matches!(
        err,
        LexError::InvalidIdentifier {
            offset: 19,
            message: "A numbered identifier must contain only digits.",
        }
    ));
}

/// EXPECTED FAIL
///
/// Sigil name/number should not exceed `u64::MAX`.
/// Returns LexError::InvalidIdentifier.
///
/// Input content:
/// ```ll
/// define void @f() {
///   %99999999999999999999999 = add i32 1, 2
/// }
/// ```
#[test]
fn lex_err_identifier_overflow() {
    let err = Lexer::new("define void @f() { %99999999999999999999999 = add i32 1, 2 }")
        .lex()
        .expect_err("overflowing numbered identifier should not lex");
    assert!(matches!(
        err,
        LexError::InvalidIdentifier {
            offset: 19,
            message: "Identifier number exceeds u64 range.",
        }
    ));
}

/// EXPECTED FAIL
///
/// Fails on a `-` not followed by a digit.
/// Returns LexError::InvalidNumber.
///
/// Input content:
/// ```ll
/// define i32 @f() {
///   ret i32 -
/// }
/// ```
#[test]
fn lex_err_bare_minus() {
    let err = Lexer::new("define i32 @f() { ret i32 - }")
        .lex()
        .expect_err("bare `-` should not lex");
    assert!(matches!(
        err,
        LexError::InvalidNumber {
            offset: 26,
            message: "Expected a digit after '-'",
        }
    ));
}

/// EXPECTED FAIL
///
/// Fails on a floating-point literal (only decimal integer literals are supported).
/// Returns LexError::InvalidNumber.
///
/// Input content:
/// ```ll
/// define i32 @f() {
///   ret i32 1.5
/// }
/// ```
#[test]
fn lex_err_float_literal() {
    let err = Lexer::new("define i32 @f() { ret i32 1.5 }")
        .lex()
        .expect_err("`1.5` should not lex");
    assert!(matches!(
        err,
        LexError::InvalidNumber {
            offset: 26,
            message: "Only decimal integer literals are supported.",
        }
    ));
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
    assert!(matches!(
        err,
        LexError::UnexpectedByte {
            byte: b'+',
            offset: 73,
        }
    ));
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
    assert!(matches!(
        err,
        LexError::InvalidIdentifier {
            offset: 81,
            message: "Quoted identifiers are currently not supported.",
        }
    ));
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
    assert!(matches!(
        err,
        LexError::InvalidNumber {
            offset: 95,
            message: "Only decimal integer literals are supported.",
        }
    ));
}
