use chumsky::prelude::*;
use serde::Serialize;

use crate::{
    ast::{Token, path::Path},
    number::Number,
};

#[derive(Debug, Clone, PartialEq, Serialize, Hash)]
pub enum Ident {
    Ident(String),
    Path(Path),
}

impl Ident {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = select! {
            Token::Identifier(ident) => ident
        }
        .map(Self::Ident);

        choice((Path::parser().map(Self::Path), ident))
    }
}
