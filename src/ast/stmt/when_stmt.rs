use chumsky::prelude::*;
use either::Either;
use serde::Serialize;

use crate::ast::{Expr, ident::Ident, Stmt, Token, block_stmt::BlockStmt};

#[derive(Debug, Clone, Serialize)]
pub struct WhenStmt {
    base_case: Either<Expr, Ident>,
    body: Either<Expr, BlockStmt>,
}

impl WhenStmt {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = Ident::parser().boxed();
        let expr = Expr::parser().boxed();
        let block_stmt = BlockStmt::parser(stmt.clone()).boxed();

        let expr_maybe_delim = expr
            .clone()
            .delimited_by(just(Token::ParenOpen), just(Token::ParenClose))
            .or(expr.clone());

        just(Token::When)
            .ignore_then(choice((
                expr_maybe_delim.map(Either::Left),
                ident.clone().map(Either::Right),
            )))
            .then(choice((
                expr.clone().map(Either::Left),
                block_stmt.clone().map(Either::Right),
            )))
            .map(|(base_case, body)| Self { base_case, body })
            .labelled("When Statement")
    }
}
