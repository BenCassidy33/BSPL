use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{nodes::{Ident, IdentOrPath}, token::Token};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Generic(pub Ident, pub Option<Vec<IdentOrPath>>);

impl Generic {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = Ident::parser().boxed();
        let ident_or_path = IdentOrPath::parser().boxed();

        ident
            .clone()
            .then(
                just(Token::Colon)
                    .then(
                        ident_or_path
                            .clone()
                            .separated_by(just(Token::Plus))
                            .collect::<Vec<_>>(),
                    )
                    .or_not(),
            )
            .map(|(ident, bounds)| match bounds {
                Some((_, bounds)) => Self(ident, Some(bounds)),
                None => Self(ident, None),
            })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GenericDecl(pub Vec<Generic>);

impl GenericDecl {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        Generic::parser()
            .separated_by(just(Token::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(Token::CaretOpen), just(Token::CaretClose))
            .map(|g| Self(g))
            .labelled("Generic Decleration")
    }
}
