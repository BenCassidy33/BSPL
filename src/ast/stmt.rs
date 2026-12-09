use crate::ast::{Expr, Ident, Token};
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
    VariableDecl(Box<VariableDecleration>),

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
            let ident = Ident::parser().boxed();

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

            let ty_parser = just(Token::Amp)
                .or(just(Token::Star))
                .or_not()
                .then(just(Token::Mut).or_not())
                .then(ident.clone())
                .map(|((ref_kw, mut_kw), ident)| Ty {
                    ty_ident: ident,
                    is_mut: mut_kw.is_some(),
                    is_ref: ref_kw.as_ref().is_some_and(|kw| *kw == Token::Amp),
                    is_ptr: ref_kw.as_ref().is_some_and(|kw| *kw == Token::Star),
                });

            // TODO: Custom Type Parser
            let var_decl = choice((just(Token::Let), just(Token::Const), just(Token::Static)))
                .then(just(Token::Mut).or_not())
                .then(ident.clone())
                .then(just(Token::Colon).ignore_then(ty_parser.clone()).or_not())
                .then_ignore(just(Token::Assign))
                .then(body.clone())
                .map(|((((decl_prefix, mut_kw), ident), ty), body)| {
                    Self::VariableDecl(Box::new(VariableDecleration {
                        is_const: decl_prefix == Token::Const,
                        is_static: decl_prefix == Token::Static,
                        is_mut: mut_kw.is_some(),
                        ident,
                        ty,
                        body,
                    }))
                });

            choice((
                var_decl,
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

#[derive(Debug, Clone)]
pub struct Ty {
    ty_ident: Ident,
    is_mut: bool,
    is_ref: bool,
    is_ptr: bool,
}

#[derive(Debug, Clone)]
pub struct VariableDecleration {
    is_const: bool,
    is_static: bool,
    is_mut: bool,
    ident: Ident,
    ty: Option<Ty>,
    body: Stmt,
}
