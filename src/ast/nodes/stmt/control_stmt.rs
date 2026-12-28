use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{Token, nodes::expr::Expr};

#[derive(Debug, Clone, Serialize)]
pub enum JumpStmtKind {
    Break,
    Continue,
    Yield,
    Defer,
    Return,
}

#[derive(Debug, Clone, Serialize)]
pub struct ControlStmt {
    pub kind: JumpStmtKind,
    pub body: Option<Expr>,
}

impl ControlStmt {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let expr = Expr::parser().boxed();

        choice((
            just(Token::Break).to(JumpStmtKind::Break),
            just(Token::Continue).to(JumpStmtKind::Continue),
            just(Token::Yield).to(JumpStmtKind::Yield),
            just(Token::Defer).to(JumpStmtKind::Defer),
            just(Token::Return).to(JumpStmtKind::Return),
        ))
        .then(expr.clone().or_not())
        .map(|(kind, body)| Self { kind, body })
        .labelled("Control Statement")
    }
}
