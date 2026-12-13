use bspl::{
    ast::{AST, Stmt, Token},
    errors::SyntaxError,
};
use chumsky::Parser;
use logos::Logos;

fn main() -> miette::Result<()> {
    // let example = std::fs::read_to_string("./examples/calc.bspl").unwrap();

    let example = r#"
trait Shape {
    fn area(&self): u32
    fn perimiter(): u32
}

fn main() {
    let x = y
    let z = 3

    z + x
}

"#;
    dbg!(example);

    let tree = AST::parse(example)?;
    println!("{:#?}", tree);

    Ok(())
}
