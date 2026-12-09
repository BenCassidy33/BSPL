use chumsky::prelude::*;

use crate::ast::{Expr, Stmt, Token};

#[derive(Debug, Clone)]
enum JumpStmtKind {
    Break,
    Continue,
    Yield,
    Throw,
    Defer,
    Return,
}

#[derive(Debug, Clone)]
pub struct ControlStmt {
    kind: JumpStmtKind,
    body: Option<Expr>,
}

impl ControlStmt {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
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
    }
}
