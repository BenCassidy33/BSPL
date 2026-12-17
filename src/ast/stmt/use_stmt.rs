use crate::ast::{ident::Ident, path::Path, token::Token};
use chumsky::prelude::*;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct UseStmt {
    path: Path,
}

impl UseStmt {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        just(Token::Use)
            .ignore_then(Path::parser())
            .then_ignore(just(Token::SemiColon))
            .map(|path| Self { path })
    }
}
