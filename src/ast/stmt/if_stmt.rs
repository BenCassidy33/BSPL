use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{Expr, Stmt, Token, block_stmt::BlockStmt};

#[derive(Debug, Clone, Serialize)]
pub struct IfStmtPart {
    base_case: Option<Expr>,
    body: BlockStmt,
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
            .then(BlockStmt::parser(stmt.clone()))
            .map(|(base_case, body)| Self {
                base_case: Some(base_case),
                body,
            });

        let else_part = just(Token::Else)
            .ignore_then(BlockStmt::parser(stmt.clone()))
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
            .map(Self).labelled("if Statement")
    }
}
