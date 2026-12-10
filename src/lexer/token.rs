use crate::core::span::Span;

#[derive(Debug, PartialEq)]
pub enum TokenKind {
    // 关键字
    Int,
    Void,
    Bool,
    Char,
    Short,
    Long,
    Float,
    Double,
    String,

    If,
    Else,
    While,
    Return,

    True,
    False,
    // 标识符和字面量
    Identifier(String), // 如 age， name等标识符
    Integer(i64), // 2，6 等i64bit 数字
    FloatLiteral(f64), // 3.5等浮点数
    StringLiteral(String), // "zhoujin"等字符串
    CharLiteral(char),  // 'a', 'b'等字符
    //操作符
    Equal, // =
    
    Semicolon, // ;
    Dot, // .

    // 算数运算符
    Plus, // +
    Minus, // -
    Star, // *
    Slash, // /
    Percent, // %

    // 比较运算符
    EqualEqual, // ==
    BangEqual, // !=
    Greater, // >
    Less, // <
    GreaterEqual, // >=
    LessEqual, // <=

    // 逻辑运算符
    AndAnd, // &&
    OrOr, // ||

    // 其他分隔符
    LeftParen, // (
    RightParen, // )
    LeftBrace, // {
    RightBrace, // }
    Comma, // ,

    // 位运算符
    And, // &
    Or, // |
    Bang, // !
}

#[derive(Debug, PartialEq)]
pub struct  Token {
    pub kind: TokenKind,
    pub span: Span,
}