use chumsky::prelude::*;
use either::Either;
use serde::Serialize;

use crate::ast::{
    nodes::{BlockStmt, Destructure, Ident, IdentOrPath, Path, RangeStmt, expr::Expr, stmt::Stmt},
    token::Token,
};

#[derive(Debug, Clone, Serialize)]
pub enum MatchStmtCase {
    MemberAccess(Path),
    Range(RangeStmt),
    Destructure(Destructure),
    Wildcard(Option<Ident>),
}

impl MatchStmtCase {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let _range = RangeStmt::parser().boxed();
        let destruct = Destructure::parser().boxed();
        let ident = Ident::parser().boxed();

        choice((
            Path::parser().map(Self::MemberAccess),
            RangeStmt::parser().map(Self::Range),
            destruct.map(Self::Destructure),
            ident.map(|ident| {
                if ident == "_" {
                    Self::Wildcard(None)
                } else {
                    Self::Wildcard(Some(ident))
                }
            }),
        ))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct MatchStmtArm {
    case: MatchStmtCase,
    body: Either<Stmt, BlockStmt>,
}

impl MatchStmtArm {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let msc = MatchStmtCase::parser().boxed();

        msc.then_ignore(just(Token::FatArrow))
            .then(choice((
                stmt.clone().map(Either::Left),
                BlockStmt::parser(stmt.clone()).map(Either::Right),
            )))
            .map(|(case, body)| Self { case, body })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct MatchStmt {
    subject: Either<IdentOrPath, Expr>,
    arms: Vec<MatchStmtArm>,
}

impl MatchStmt {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        just(Token::Match)
            .ignore_then(choice((
                IdentOrPath::parser().map(Either::Left),
                Expr::parser().map(Either::Right),
            )))
            .then(
                MatchStmtArm::parser(stmt)
                    .separated_by(just(Token::Comma))
                    .allow_trailing()
                    .collect::<Vec<_>>()
                    .delimited_by(just(Token::BraceOpen), just(Token::BraceClose)),
            )
            .map(|(subject, arms)| Self { subject, arms })
            .labelled("Match Statement")
    }
}
