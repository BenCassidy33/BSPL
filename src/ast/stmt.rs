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
        cases: Vec<(Expr, BlockStmt)>,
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

            choice((block, jump, expr.map(Self::Expr)))
        })
    }
}
