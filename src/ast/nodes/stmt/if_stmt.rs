use chumsky::prelude::*;
use either::Either;
use serde::Serialize;

use crate::ast::{nodes::{BlockStmt, expr::Expr, stmt::Stmt}, token::Token};

#[derive(Debug, Clone, Serialize)]
pub struct IfStmtPart {
    base_case: Option<Expr>,
    body: Either<Stmt, BlockStmt>,
}

impl IfStmtPart {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let expr = Expr::parser().boxed();

        let if_or_else_if = choice((just(Token::If), just(Token::ElseIf)))
            .ignore_then(
                expr.clone()
                    .delimited_by(just(Token::ParenOpen), just(Token::ParenClose))
                    .or(expr.clone()),
            )
            .then(choice((
                stmt.clone().map(Either::Left),
                BlockStmt::parser(stmt.clone()).map(Either::Right),
            )))
            .map(|(base_case, body)| Self {
                base_case: Some(base_case),
                body,
            });

        let else_part = just(Token::Else)
            .ignore_then(choice((
                stmt.clone().map(Either::Left),
                BlockStmt::parser(stmt.clone()).map(Either::Right),
            )))
            .map(|body| Self {
                base_case: None,
                body,
            });

        choice((else_part, if_or_else_if))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct IfStmt(Vec<IfStmtPart>);

impl IfStmt {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        IfStmtPart::parser(stmt.clone())
            .repeated()
            .at_least(1)
            .collect::<Vec<_>>()
            .map(Self)
            .labelled("if Statement")
    }
}
