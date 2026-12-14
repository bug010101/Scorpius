use scorpius::lexer::{lexer::Lexer, token::{TokenKind}};


#[test]
fn test_keyword() {
    let source = "int";
    let mut lexer = Lexer::new(source);

    let tokens = lexer.scan_all();

    assert_eq!(tokens.0.len(), 1);
    assert_eq!(tokens.0[0].kind, TokenKind::Int);
}

#[test]
fn test_identifier() {
    let source = "age score1 _name";
    let mut lexer = Lexer::new(source);
    let tokens = lexer.scan_all();

    assert_eq!(tokens.0.len(), 3);
    assert_eq!(tokens.0[0].kind, TokenKind::Identifier("age".to_string()));
    assert_eq!(tokens.0[1].kind, TokenKind::Identifier("score1".to_string()));
    assert_eq!(tokens.0[2].kind, TokenKind::Identifier("_name".to_string()));
}

#[test]
fn test_number() {
    let source = "123 232.4 343";
    let mut lexer = Lexer::new(source);
    let tokens = lexer.scan_all();

    assert_eq!(tokens.0.len(), 3);
    assert_eq!(tokens.0[0].kind, TokenKind::Integer(123));
    assert_eq!(tokens.0[1].kind, TokenKind::FloatLiteral(232.4));
    assert_eq!(tokens.0[2].kind, TokenKind::Integer(343));
}


#[test]
fn test_number_edge_cases() {
    let mut lexer = Lexer::new("123 45.67 89.");

    let tokens = lexer.scan_all();

    let expected = vec![
        TokenKind::Integer(123),
        TokenKind::FloatLiteral(45.67),
        TokenKind::Integer(89),
        TokenKind::Dot,
    ];

    let actual: Vec<TokenKind> = tokens.0
        .into_iter()
        .map(|token| token.kind)
        .collect();

    assert_eq!(actual, expected);
}

#[test]
fn test_token() {
    let source = "int age = 5;";
    let mut lexer = Lexer::new(source);
    let tokens = lexer.scan_all();

    assert_eq!(tokens.0.len(), 5);
    assert_eq!(tokens.0.into_iter().map(|a| a.kind).collect::<Vec<_>>(), vec![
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

    assert_eq!(tokens.0.len(), 5);

    assert_eq!(tokens.0[0].span.start, 0);
    assert_eq!(tokens.0[0].span.end, 3);

    assert_eq!(tokens.0[1].span.start, 4);
    assert_eq!(tokens.0[1].span.end, 7);

    assert_eq!(tokens.0[2].span.start, 8);
    assert_eq!(tokens.0[2].span.end, 9);

    assert_eq!(tokens.0[3].span.start, 10);
    assert_eq!(tokens.0[3].span.end, 11);

    assert_eq!(tokens.0[4].span.start, 11);
    assert_eq!(tokens.0[4].span.end, 12);
}

#[test]
fn test_unicode_span() {
    let mut lexer = Lexer::new("'中'");
    let tokens = lexer.scan_all();
    println!("{:?}", tokens.0[0].kind);
    assert_eq!(tokens.0[0].span.start, 0);
    assert_eq!(tokens.0[0].span.end, 5);
}

#[test]
fn test_string_literal() {
    let source = r#""hello" "SCORPIUS" "缺陷""#;
    let mut lexer = Lexer::new(source);
    let tokens = lexer.scan_all();

    assert_eq!(tokens.0.len(), 3);

    assert_eq!(
        tokens.0[0].kind,
        TokenKind::StringLiteral("hello".to_string())
    );

    assert_eq!(
        tokens.0[1].kind,
        TokenKind::StringLiteral("SCORPIUS".to_string())
    );

    assert_eq!(
        tokens.0[2].kind,
        TokenKind::StringLiteral("缺陷".to_string())
    );
}

#[test]
#[should_panic(expected = "Unterminated string literal")]
fn test_unterminated_string() {
    let mut lexer = Lexer::new("\"hello");
    lexer.scan_all();
}

#[test]
fn test_char_literal() {
    let mut lexer = Lexer::new("'a' '中'");
    let tokens = lexer.scan_all();

    assert_eq!(tokens.0[0].kind, TokenKind::CharLiteral('a'));
    assert_eq!(tokens.0[1].kind, TokenKind::CharLiteral('中'));
}

#[test]
fn test_operators() {
    let mut lexer = Lexer::new("= == ! != < <= > >= & && | ||");

    let tokens = lexer.scan_all();

    let expected = vec![
        TokenKind::Equal,
        TokenKind::EqualEqual,
        TokenKind::Bang,
        TokenKind::BangEqual,
        TokenKind::Less,
        TokenKind::LessEqual,
        TokenKind::Greater,
        TokenKind::GreaterEqual,
        TokenKind::And,
        TokenKind::AndAnd,
        TokenKind::Or,
        TokenKind::OrOr,
    ];

    let actual: Vec<TokenKind> = tokens.0
        .into_iter()
        .map(|token| token.kind)
        .collect();

    assert_eq!(actual, expected);
}


#[test]
fn test_line_comment() {
    let mut lexer = Lexer::new("int a; // this is a comment\nint b;");

    let tokens = lexer.scan_all();

    let expected = vec![
        TokenKind::Int,
        TokenKind::Identifier("a".to_string()),
        TokenKind::Semicolon,
        TokenKind::Int,
        TokenKind::Identifier("b".to_string()),
        TokenKind::Semicolon,
    ];

    let actual: Vec<TokenKind> = tokens.0
        .into_iter()
        .map(|token| token.kind)
        .collect();

    assert_eq!(actual, expected);
}

#[test]
fn test_block_comment() {
    let mut lexer = Lexer::new("int a; /* this is a comment\nint b;*/");

    let tokens = lexer.scan_all();

    let expected = vec![
        TokenKind::Int,
        TokenKind::Identifier("a".to_string()),
        TokenKind::Semicolon,
        // TokenKind::Int,
        // TokenKind::Identifier("b".to_string()),
        // TokenKind::Semicolon,
    ];

    let actual: Vec<TokenKind> = tokens.0
        .into_iter()
        .map(|token| token.kind)
        .collect();

    assert_eq!(actual, expected);
}

#[test]
fn test_block_comment_then_code() {
    let mut lexer = Lexer::new("int a; /* comment */ int b;");

    let tokens = lexer.scan_all();

    let expected = vec![
        TokenKind::Int,
        TokenKind::Identifier("a".to_string()),
        TokenKind::Semicolon,
        TokenKind::Int,
        TokenKind::Identifier("b".to_string()),
        TokenKind::Semicolon,
    ];

    let actual: Vec<TokenKind> = tokens.0
        .into_iter()
        .map(|token| token.kind)
        .collect();

    assert_eq!(actual, expected);
}

#[test]
#[should_panic(expected = "Unterminated block comment")]
fn test_unterminated_block_comment() {
    let mut lexer = Lexer::new("int a; /* comment*");
    lexer.scan_all();
}

#[test]
fn test_unexpected_character() {
    let source = "int @age = 20;";
    let mut lexer = Lexer::new(source);

    let (tokens, diagnostics) = lexer.scan_all();

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, "E0001");
    println!("{:?}", diagnostics[0].span);
    // 非法字符之后仍然应该扫描出 age
    assert!(tokens.iter().any(|token| {
        token.kind == TokenKind::Identifier("age".to_string())
    }));
}