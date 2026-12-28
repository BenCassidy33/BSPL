use chumsky::prelude::*;
use serde::Serialize;

use crate::{
    ast::{nodes::expr::{Expr, ExprKind}, token::Token},
    number::Number,
};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum UnaryOp {
    Not(Expr),
    Negate(Expr),
    Deref(Expr),
    Ref(Expr),
}

impl UnaryOp {
    pub fn parser<'src>(
        expr: impl Parser<'src, &'src [Token], Expr, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
        atom: impl Parser<'src, &'src [Token], Expr, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
        postfix: impl Parser<'src, &'src [Token], Expr, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
    ) -> impl Parser<'src, &'src [Token], Expr, extra::Err<Rich<'src, Token>>> + Clone {
        choice((
            just(Token::Minus).to(0),
            just(Token::Bang).to(1),
            just(Token::Star).to(2),
            just(Token::Amp).to(3),
        ))
        .then(postfix.clone().or(atom.clone()))
        .map_with(|(op, expr), extra| Expr {
            kind: ExprKind::UnaryOp(Box::new(match op {
                0 => UnaryOp::Negate(expr),
                1 => UnaryOp::Not(expr),
                2 => UnaryOp::Deref(expr),
                3 => UnaryOp::Ref(expr),

                _ => unreachable!(),
            })),
            span: extra.span(),
        })
    }
}
