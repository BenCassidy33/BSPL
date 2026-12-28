use chumsky::{extra::Full, prelude::*};
use serde::Serialize;

use crate::{
    ast::{
        nodes::{
            Ident,
            expr::{Expr, ExprKind},
        },
        token::Token,
    },
    number::Number,
};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Atom {
    Identifier(Ident),
    NumberLiteral(Number),
    StringLiteral(String),
    CharLiteral(char),
    Grouped(Box<Expr>),
}

impl Atom {
    pub fn parser<'src>(
        expr: impl Parser<'src, &'src [Token], Expr, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
        ident: impl Parser<'src, &'src [Token], Ident, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
    ) -> impl Parser<'src, &'src [Token], Expr, extra::Err<Rich<'src, Token>>> + Clone {
        let grouped = expr
            .clone()
            .delimited_by(just(Token::ParenOpen), just(Token::ParenClose))
            .map(|group| Self::Grouped(Box::new(group)));

        choice((
            ident.clone().map(Self::Identifier),
            select! {
                Token::IntegerLiteral(lit) => Self::NumberLiteral(Number::Int(lit)),
                Token::FloatLiteral(lit) => Self::NumberLiteral(Number::Float(lit)),
                Token::StringLiteral(lit) => Self::StringLiteral(lit),
                Token::CharLiteral(lit) => Self::CharLiteral(lit)
            },
            grouped.clone(),
        ))
        .map_with(|atom, extra| Expr {
            kind: ExprKind::Atom(atom),
            span: extra.span(),
        })
    }
}
