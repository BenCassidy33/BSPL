use crate::ast::{Ident, Stmt, Token};
use chumsky::prelude::*;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Generic(Ident, Option<Vec<Ident>>);

impl Generic {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = Ident::parser().boxed();

        ident
            .clone()
            .then(
                just(Token::Colon)
                    .then(
                        ident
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

#[derive(Debug, Clone, Serialize)]
pub struct GenericDecl(Vec<Generic>);

impl GenericDecl {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        Generic::parser(stmt.clone())
            .separated_by(just(Token::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(Token::CaretOpen), just(Token::CaretClose))
            .map(|g| Self(g))
            .labelled("Generic Decleration")
    }
}
