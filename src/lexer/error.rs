
use crate::core::span::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum LexerError {
    // 遇到了不支持的字符
    UnexpectedCharacter {
        ch: char,
        span: Span,
    },
    
    // 字符串没有结束引号
    UnterminatedString {
        span: Span,
    },

    // 多行注释没有结束
    UnterminatedBlockComment {
        span: Span,
    },

    // 出现了空字符字面量 ''
    EmptyCharacterLiteral {
        span: Span,
    },

    // 字符字面量格式不合法
    InvalidCharacterLiteral {
        span: Span,
    },
}
