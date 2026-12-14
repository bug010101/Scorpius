use crate::core::span::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagnosticKind {
    LexicalError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub kind: DiagnosticKind, // 区分错误类别
    pub severity: Severity, // 诊断级别
    pub code: &'static str, // 稳定的错误代码，例如E0001，方便以后查阅和测试
    pub message: String, // 存放具体错误描述
    pub span: Span, // 定位错误在源代码中的范围
}