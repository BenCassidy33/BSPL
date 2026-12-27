use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{nodes::Ident, token::Token};

#[derive(Debug, Clone, PartialEq, Serialize, Hash)]
pub struct Path {
    pub parts: Vec<Ident>,
}

impl Path {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        Ident::parser()
            .separated_by(just(Token::Path))
            .at_least(2)
            .collect::<Vec<_>>()
            .map(|parts| Self { parts })
    }
}
