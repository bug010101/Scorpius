use scorpius::lexer::{lexer::Lexer};

fn main() {
   let str = String::from("string name = 1;");
   let mut lexer = Lexer::new(&str);
   let tokens = lexer.scan_all();
   for token in tokens.0 {
      println!("{:?}", token);
   }
}