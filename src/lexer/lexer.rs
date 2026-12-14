use crate::core::span::Span;
use crate::diagnostics::diagnostic::{Severity, Diagnostic, DiagnosticKind};
use crate::lexer::token::Token;
use crate::lexer::token::TokenKind;
pub struct Lexer<'a> {
   source: &'a str,
   position: usize, 
   diagnostics: Vec<Diagnostic>,
}

impl<'a> Lexer<'a> {
    /// 返回生成器
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            position: 0,
            diagnostics: Vec::new(),
        }
    }
    /// 判断当前是否扫描到最后了
    fn is_at_end(&self) -> bool {
        self.position >= self.source.len()
    }
    /// 返回当前位置的字符
    fn peek(&self) -> Option<char> {
        self.source[self.position..].chars().next()
    }
    
    /// 查看下一个字符
    fn peek_next(&self) -> Option<char> {
        let mut chars = self.source[self.position..].chars();
        chars.next()?;
        chars.next()
    }
    
    /// 往后移动一个字符（不是字节），并返回移动前到移动后之间的字符
    fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.position += ch.len_utf8();

        Some(ch)
    }
    /// 跳过空格
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }      
    }

    /// 判断是否是合法标识符，只能以大小写字母或_开头
    fn is_identifier_start(ch: char) -> bool {
        ch.is_ascii_alphabetic() || ch == '_'
    }
    /// 判断合法标识符中间部分是否是合法的，只能存在大小写字母或数字或_
    fn is_identifier_continue(ch: char) -> bool {
        ch.is_ascii_alphanumeric() || ch == '_'
    }
    /// 已确定是合法开头的标识符，往后扫描\
    /// 返回具体的标识符枚举类型
    fn scan_identifier(&mut self, start: usize) -> TokenKind {
        // let start = self.position;

        while let Some(ch) = self.peek() {
            if Self::is_identifier_continue(ch) {
                self.advance();
            } else {
                break;
            }
        }

        let text = &self.source[start..self.position];

        match text {
            "int" => TokenKind::Int,
            "void" => TokenKind::Void,
            "bool" => TokenKind::Bool,
            "char" => TokenKind::Char,
            "short" => TokenKind::Short,
            "long" => TokenKind::Long,
            "float" => TokenKind::Float,
            "double" => TokenKind::Double,
            "string" => TokenKind::String,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "return" => TokenKind::Return,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            _ => TokenKind::Identifier(text.to_string()),
        }
    }

    /// 扫描数字
    fn scan_number(&mut self, start: usize) -> TokenKind {
        // 读取整数部分
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                self.advance();
            } else {
                break;
            }
        }
        // 读取小数部分
        if self.peek() == Some('.') {
            let is_next_digit = self.peek_next().is_some_and(|ch| ch.is_ascii_digit());
            // 如果小数点后面是数字
            if is_next_digit {
                self.advance(); // 往后跳一个
                while let Some(ch) = self.peek() {
                    if ch.is_ascii_digit() {
                        self.advance();
                    } else {
                        break;
                    }
                }

                let text = &self.source[start..self.position];
                return TokenKind::FloatLiteral(
                    text.parse::<f64>().expect("Invalid float literal")
                )
            }

        }
        // 不是小数点，直接返回当前整数
        let text = &self.source[start..self.position];
        TokenKind::Integer(
            text.parse::<i64>().expect("Invalid Number literal")
        ) 

    }

    /// 字符串扫描
    fn scan_string(&mut self, start: usize) -> TokenKind { 
        while let Some(ch) = self.peek() {
            if ch != '"' {
                self.advance();
            } else {
                break;
            }
        }
        match self.peek() {
            Some('"') => {
                let text = &self.source[start+1..self.position];
                self.advance();
                return TokenKind::StringLiteral(text.to_string());
            },
            None => panic!("Unterminated string literal"),
            Some(_) => unreachable!(),
        }
    }

    /// 单字符扫描
    fn scan_char(&mut self) -> TokenKind {
        let value = match self.advance() {
            Some('\'') => panic!("Empty character literal"),
            Some(ch) => ch,
            None => panic!("Unterminated character literal"),
        };

        match self.peek() {
            Some('\'') => {
                self.advance();
                TokenKind::CharLiteral(value)
            },
            _ => panic!("Invalid character literal"),
        }
    }

    /// 单行注释扫描
    fn skip_line_comment(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == '\n' {
                break;
            }
            self.advance();
        }
    }

    /// 多行注释扫描
    fn skip_block_comment(&mut self) {
        loop {
            // /* */
            match self.advance() {
                Some('*') => {
                    if self.peek() == Some('/') {
                        self.advance();
                        return;
                    }
                },
                Some(_) => {},
                None => panic!("Unterminated block comment"),
            }
        }
    }

    /// 扫描完整token\
    /// 跳过空格并判断是标识符，数字，还是操作符等
    fn scan_token(&mut self) -> Option<Token> {
        loop {
            // 跳过空格
            self.skip_whitespace();
            if self.is_at_end() {
                return None;
            }
            // 找到第一个ch
            let start = self.position;
            let ch = self.advance()?;
            
            // 匹配
            let kind = match ch {
                ch if Self::is_identifier_start(ch) => {
                    self.scan_identifier(start)
                },
                ch if ch.is_ascii_digit() => {
                    self.scan_number(start)
                },
                ch if ch == '"' => {
                    self.scan_string(start)
                },
                ch if ch == '\'' => {
                    self.scan_char()
                },
                '(' => TokenKind::LeftParen,
                ')' => TokenKind::RightParen,
                '{' => TokenKind::LeftBrace,
                '}' => TokenKind::RightBrace,
                ',' => TokenKind::Comma,
                ';' => TokenKind::Semicolon,

                '+' => TokenKind::Plus,
                '-' => TokenKind::Minus,
                '*' => TokenKind::Star,
                '/' => {
                    match self.peek() {
                        Some('*') => {
                            self.advance();
                            self.skip_block_comment();
                            continue;
                        },
                        Some('/') => {
                            self.advance();
                            self.skip_line_comment();
                            continue;
                        },
                        _ => TokenKind::Slash,
                    }
                },
                '%' => TokenKind::Percent,

                '=' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::EqualEqual
                    } else {
                        TokenKind::Equal
                    }
                },
                '>' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::GreaterEqual
                    } else {
                        TokenKind::Greater
                    }
                },
                '<' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::LessEqual
                    } else {
                        TokenKind::Less
                    }
                },
                '!' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::BangEqual
                    } else {
                        TokenKind::Bang
                    }
                },
                '&' => {
                    if self.peek() == Some('&') {
                        self.advance();
                        TokenKind::AndAnd
                    } else {
                        TokenKind::And
                    }
                },
                '|' => {
                    if self.peek() == Some('|') {
                        self.advance();
                        TokenKind::OrOr
                    } else {
                        TokenKind::Or
                    }
                },
                '.' => {
                    TokenKind::Dot
                },
                _ => {
                    self.diagnostics.push(Diagnostic { 
                        kind: DiagnosticKind::LexicalError,
                        severity: Severity::Error,
                        code: "E0001",
                        message: format!("Unexpected character: {}", ch),
                        span: Span {
                            start,
                            end: self.position,
                        }  
                    });
                    continue;
                }
            };
            // 返回token
            return Some(Token { kind, span: Span {
                start,
                end: self.position
            } });
        }
    }

    pub fn scan_all(&mut self) -> (Vec<Token>, Vec<Diagnostic>) {
        let mut tokens: Vec<Token> = Vec::new();
        while let Some(token) = self.scan_token() {
            tokens.push(token);
        }
        (tokens, std::mem::take(&mut self.diagnostics)) // take返回原来的值，并给原来的值赋予一个默认值，方便继续使用
    }
}