use crate::ast::{Expr, Token};
use chumsky::prelude::*;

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
pub struct BlockStmt {
    stmts: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Expr(Expr),

    Jump {
        kind: JumpStmtKind,
        label: Option<Expr>,
    },

    Block(BlockStmt),

    If {
        base_case: Expr,
        body: Box<Stmt>,
    },

    When {
        base_case: Expr,
        body: Box<Stmt>,
    },

    Loop {
        body: Box<Stmt>,
    },

    Return {
        body: Option<Expr>,
    },
}

impl Stmt {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        recursive(|stmt| {
            let expr = Expr::parser().boxed();

            let jump = choice((
                just(Token::Break).to(JumpStmtKind::Break),
                just(Token::Continue).to(JumpStmtKind::Continue),
                just(Token::Yield).to(JumpStmtKind::Yield),
                just(Token::Defer).to(JumpStmtKind::Defer),
            ))
            .then(expr.clone().or_not())
            .map(|(kind, label)| Self::Jump { kind, label });

            let block = stmt
                .clone()
                .then_ignore(just(Token::SemiColon).or_not())
                .repeated()
                .collect::<Vec<_>>()
                .delimited_by(just(Token::BraceOpen), just(Token::BraceClose))
                .map(|stmts| Self::Block(BlockStmt { stmts }));

            let body = block.clone().or(stmt.clone());

            // TODO: Replace with with a custom if case statement parser
            // TODO: Else If Statements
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
                .ignore_then(block.clone().or(stmt.clone()))
                .map(|body| Self::Loop {
                    body: Box::new(body),
                });

            let return_stmt = just(Token::Return)
                .ignore_then(expr.clone().or_not())
                .map(|body| Self::Return { body });

            choice((
                return_stmt,
                if_stmt,
                while_stmt,
                when_stmt,
                loop_stmt,
                block,
                jump,
                expr.map(Self::Expr),
            ))
        })
    }
}
