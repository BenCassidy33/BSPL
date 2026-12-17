use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::token::Token;

#[derive(Debug, Clone, PartialEq, Serialize, Hash)]
pub struct Path {
    parts: Vec<String>,
}

impl Path {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        select! {
            Token::Identifier(ident) => ident
        }
        .separated_by(just(Token::Path))
        .at_least(2)
        .collect::<Vec<_>>()
        .map(|parts| Self { parts })
    }
}
