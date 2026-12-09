#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    // 起始位置
   pub start: usize,
   // 结束位置
   pub end: usize, 
}