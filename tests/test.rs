use ssa_rs::lex::Identifier;
use ssa_rs::lex::TokenKind;

#[test]
fn test_lex() {
    let file = |x: &str| std::fs::read_to_string(&x).expect("File should exist.");
    let basic = file("tests/basic.ll");
    let decl = file("tests/decl.ll");

    let basic_lexer = ssa_rs::lex::Lexer::new(basic.as_ref());
    let decl_lexer = ssa_rs::lex::Lexer::new(decl.as_ref());

    let basic_tokens = basic_lexer.lex().expect("Should have succeeded");
    let decl_tokens = decl_lexer.lex().expect("Should ahve succeeded");

    let basic_vec: Vec<TokenKind> = vec![
        TokenKind::Define,
        TokenKind::Void,
        TokenKind::Global(Identifier::Named("main".to_string())),
        TokenKind::Lparen,
        TokenKind::Rparen,
        TokenKind::Lbrace,
        TokenKind::Ret,
        TokenKind::Void,
        TokenKind::Rbrace,
    ];
    let decl_vec: Vec<TokenKind> = vec![
        TokenKind::Declare,
        TokenKind::Void,
        TokenKind::Global(Identifier::Named("initialize".to_string())),
        TokenKind::Lparen,
        TokenKind::Rparen,
        TokenKind::Define,
        TokenKind::Void,
        TokenKind::Global(Identifier::Named("main".to_string())),
        TokenKind::Lparen,
        TokenKind::Rparen,
        TokenKind::Lbrace,
        TokenKind::Ret,
        TokenKind::Void,
        TokenKind::Rbrace,
    ];
    assert!(&basic_tokens.len() == &basic_vec.len());
    assert!(&decl_tokens.len() == &decl_vec.len());

    assert!(basic_vec.iter().zip(&basic_tokens).all(|(x, y)| *x == *y));
    assert!(decl_vec.iter().zip(&decl_tokens).all(|(x, y)| *x == *y));
}
