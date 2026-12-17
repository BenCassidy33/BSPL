use crate::ast::{ident::Ident, token::Token};
use chumsky::prelude::*;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct UseStmt {
    path: Ident,
}

impl UseStmt {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        just(Token::Use)
            .ignore_then(Ident::parser())
            .then_ignore(just(Token::SemiColon))
            .try_map(|ident, span| match ident {
                Ident::Path(_) => Ok(Self { path: ident }),
                _ => Err(Rich::custom(span, "Expected Path, found ident!")),
            })
    }
}
