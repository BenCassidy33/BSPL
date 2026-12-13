use chumsky::prelude::*;
use either::Either;
use serde::Serialize;

use crate::ast::{Expr, Ident, Stmt, Token, block_stmt::BlockStmt};

#[derive(Debug, Clone, Serialize)]
pub struct WhileStmt {
    base_case: Expr,
    body: Either<Expr, BlockStmt>,
}

impl WhileStmt {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let expr = Expr::parser().boxed();
        let block_stmt = BlockStmt::parser(stmt.clone()).boxed();

        just(Token::While)
            .ignore_then(
                expr.clone()
                    .delimited_by(just(Token::ParenOpen), just(Token::ParenClose))
                    .or(expr.clone()),
            )
            .then(choice((
                expr.clone().map(Either::Left),
                block_stmt.clone().map(Either::Right),
            )))
            .map(|(base_case, body)| Self { base_case, body })
            .labelled("While Statement")
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct LoopStmt {
    body: Either<Expr, BlockStmt>,
}

impl LoopStmt {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let expr = Expr::parser().boxed();
        let block_stmt = BlockStmt::parser(stmt.clone()).boxed();

        just(Token::Loop)
            .ignore_then(choice((
                expr.clone().map(Either::Left),
                block_stmt.clone().map(Either::Right),
            )))
            .map(|body| Self { body })
            .labelled("Loop Statement")
    }
}

