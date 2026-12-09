use scorpius::lexer::{lexer::Lexer, token::{TokenKind}};


#[test]
fn test_keyword() {
    let source = "int";
    let mut lexer = Lexer::new(source);

    let tokens = lexer.scan_all();

    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].kind, TokenKind::Int);
}

#[test]
fn test_identifier() {
    let source = "age score1 _name";
    let mut lexer = Lexer::new(source);
    let tokens = lexer.scan_all();

    assert_eq!(tokens.len(), 3);
    assert_eq!(tokens[0].kind, TokenKind::Identifier("age".to_string()));
    assert_eq!(tokens[1].kind, TokenKind::Identifier("score1".to_string()));
    assert_eq!(tokens[2].kind, TokenKind::Identifier("_name".to_string()));
}

#[test]
fn test_number() {
    let source = "123 232.4 343";
    let mut lexer = Lexer::new(source);
    let tokens = lexer.scan_all();

    assert_eq!(tokens.len(), 3);
    assert_eq!(tokens[0].kind, TokenKind::Integer(123));
    assert_eq!(tokens[1].kind, TokenKind::FloatLiteral(232.4));
    assert_eq!(tokens[2].kind, TokenKind::Integer(343));
}

#[test]
fn test_token() {
    let source = "int age = 5;";
    let mut lexer = Lexer::new(source);
    let tokens = lexer.scan_all();

    assert_eq!(tokens.len(), 5);
    assert_eq!(tokens.into_iter().map(|a| a.kind).collect::<Vec<_>>(), vec![
        TokenKind::Int, 
        TokenKind::Identifier("age".to_string()), 
        TokenKind::Equal,
        TokenKind::Integer(5),
        TokenKind::Semicolon
    ])
}

#[test]
fn test_token_span() {
    let source = "int age = 5;";
    let mut lexer = Lexer::new(source);
    let tokens = lexer.scan_all();

    assert_eq!(tokens.len(), 5);

    assert_eq!(tokens[0].span.start, 0);
    assert_eq!(tokens[0].span.end, 3);

    assert_eq!(tokens[1].span.start, 4);
    assert_eq!(tokens[1].span.end, 7);

    assert_eq!(tokens[2].span.start, 8);
    assert_eq!(tokens[2].span.end, 9);

    assert_eq!(tokens[3].span.start, 10);
    assert_eq!(tokens[3].span.end, 11);

    assert_eq!(tokens[4].span.start, 11);
    assert_eq!(tokens[4].span.end, 12);
}

#[test]
fn test_string_literal() {
    let source = r#""hello" "SCORPIUS" "缺陷""#;
    let mut lexer = Lexer::new(source);
    let tokens = lexer.scan_all();

    assert_eq!(tokens.len(), 3);

    assert_eq!(
        tokens[0].kind,
        TokenKind::StringLiteral(r#""hello""#.to_string())
    );

    assert_eq!(
        tokens[1].kind,
        TokenKind::StringLiteral(r#""SCORPIUS""#.to_string())
    );

    assert_eq!(
        tokens[2].kind,
        TokenKind::StringLiteral(r#""缺陷""#.to_string())
    );
}