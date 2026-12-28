use chumsky::{extra::Full, prelude::*};
use serde::Serialize;

use crate::ast::{
    nodes::expr::{Expr, ExprKind},
    token::Token,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum EqualityOp {
    Eq,
    NotEq,
    LessThan,
    GreaterThan,
    LessThanEq,
    GreaterThanEq,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Equality {
    pub op: EqualityOp,
    pub left: Expr,
    pub right: Expr,
}

impl Equality {
    pub fn parser<'src>(
        expr: impl Parser<'src, &'src [Token], Expr, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
        atom: impl Parser<'src, &'src [Token], Expr, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
    ) -> impl Parser<'src, &'src [Token], Expr, extra::Err<Rich<'src, Token>>> + Clone {
        atom.clone()
            .then(choice((
                just(Token::Equals).to(EqualityOp::Eq),
                just(Token::NotEquals).to(EqualityOp::NotEq),
                just(Token::CaretOpen).to(EqualityOp::LessThan),
                just(Token::CaretClose).to(EqualityOp::GreaterThan),
                just(Token::LtEquals).to(EqualityOp::LessThanEq),
                just(Token::FatArrow).to(EqualityOp::GreaterThanEq),
            )))
            .then(expr.clone())
            .map_with(|((left, op), right), extra| Expr {
                kind: ExprKind::Equality(Box::new(Equality { op, left, right })),
                span: extra.span(),
            })
    }
}
