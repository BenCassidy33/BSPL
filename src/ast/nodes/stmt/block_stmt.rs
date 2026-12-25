use crate::ast::{Stmt, Token};
use chumsky::prelude::*;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct BlockStmt {
    pub stmts: Vec<Stmt>,
}

impl BlockStmt {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        stmt.clone()
            .then_ignore(just(Token::SemiColon).or_not())
            .repeated()
            .collect::<Vec<_>>()
            .delimited_by(just(Token::BraceOpen), just(Token::BraceClose))
            .map(|stmts| Self { stmts })
            .labelled("Block Statement")
    }
}
