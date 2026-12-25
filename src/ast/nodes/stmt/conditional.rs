use chumsky::prelude::*;

use crate::ast::{Token, nodes::BlockStmt, expr::Expr, stmt::Stmt};

#[derive(Debug, Clone)]
pub enum ConditionalStmt {
    If { base_case: Expr, body: Box<Stmt> },
    When { base_case: Expr, body: Box<Stmt> },
    While { base_case: Expr, body: Box<Stmt> },
    Loop { body: Box<Stmt> },
}

impl ConditionalStmt {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let expr = Expr::parser().boxed();
        let block = BlockStmt::parser(stmt.clone()).boxed();
        let body = block.clone().map(Stmt::Block).or(stmt.clone()).boxed();

        let if_stmt = just(Token::If)
            .ignore_then(expr.clone())
            .then(
                body.clone()
                    .delimited_by(just(Token::ParenOpen), just(Token::ParenClose))
                    .or(body.clone()),
            )
            .map(|(base_case, body)| Self::If {
                base_case,
                body: Box::new(body),
            });

        let when_stmt = just(Token::When)
            .ignore_then(expr.clone())
            .then(
                body.clone()
                    .delimited_by(just(Token::ParenOpen), just(Token::ParenClose))
                    .or(body.clone()),
            )
            .map(|(base_case, body)| Self::When {
                base_case,
                body: Box::new(body),
            });

        let while_stmt = just(Token::While)
            .ignore_then(expr.clone())
            .then(
                body.clone()
                    .delimited_by(just(Token::ParenOpen), just(Token::ParenClose))
                    .or(body.clone()),
            )
            .map(|(base_case, body)| Self::When {
                base_case,
                body: Box::new(body),
            });

        let loop_stmt = just(Token::Loop)
            .then(
                body.clone()
                    .delimited_by(just(Token::BraceOpen), just(Token::BraceClose)),
            )
            .map(|(_, body)| Self::Loop {
                body: Box::new(body),
            });

        choice((if_stmt, when_stmt, while_stmt, loop_stmt))
    }
}
