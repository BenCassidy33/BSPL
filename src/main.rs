use bspl::ast::{Expr, Token};
use chumsky::Parser;
use logos::Logos;

fn main() {
    let example = "c + a * b";

    let tokens = Token::lexer(&example)
        .filter_map(|token| token.ok())
        .collect::<Vec<_>>();

    dbg!(&tokens);

    let expr_parser = Expr::parser()
        .parse(tokens.as_slice())
        .into_result()
        .unwrap();

    println!("{:#?}", expr_parser);
}
