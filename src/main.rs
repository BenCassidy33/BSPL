use bspl::{
    ast::{Stmt, Token},
    errors::SyntaxError,
};
use chumsky::Parser;
use logos::Logos;

fn main() -> miette::Result<()> {
    // let example = std::fs::read_to_string("./examples/calc.bspl").unwrap();

    let example = r#"match a {
        0..1 => print("Hello!"),
        Test { name: name, age: age1 } => print(""),
        n => {
            print("{:?}", n)
        }
    }"#;
    dbg!(example);
    let tokens = Token::lexer(example)
        .filter_map(|token| token.ok())
        .collect::<Vec<_>>();

    let ast = Stmt::parser()
        .parse(tokens.as_slice())
        .into_result()
        .map_err(|errors| {
            let error = errors.into_iter().next().unwrap();

            SyntaxError::new(example, error)
        })?;

    println!("{:#?}", ast);

    Ok(())
}
