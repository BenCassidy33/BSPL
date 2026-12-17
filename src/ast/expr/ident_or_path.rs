use crate::ast::{ident::Ident, path::Path, token::Token};
use chumsky::prelude::*;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Hash)]
pub enum IdentOrPath {
    Ident(Ident),
    Path(Path),
}

impl IdentOrPath {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        choice((
            Path::parser().map(Self::Path),
            Ident::parser().map(Self::Ident),
        ))
    }
}
