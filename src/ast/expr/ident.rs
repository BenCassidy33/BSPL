use chumsky::prelude::*;
use serde::Serialize;

use crate::{ast::Token, number::Number};

#[derive(Debug, Clone, PartialEq, Serialize, Hash)]
pub enum Ident {
    Ident(String),
    Path(Vec<String>),
}

impl Ident {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        select! {
            Token::Identifier(ident) => ident
        }
        .separated_by(just(Token::Path))
        .at_least(1)
        .collect::<Vec<_>>()
        .map(|mut path| {
            if path.len() == 1 {
                Self::Ident(path.pop().unwrap())
            } else {
                Self::Path(path)
            }
        })
    }
}

