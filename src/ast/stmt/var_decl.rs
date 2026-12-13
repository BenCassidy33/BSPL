use chumsky::prelude::*;
use either::Either;
use serde::Serialize;

use crate::ast::{
    Ident, Stmt, Token,
    block_stmt::BlockStmt,
    destructure::{self, Destructure},
    ty_decl::Ty,
};

#[derive(Debug, Clone, Serialize)]
pub enum VarIdentKind {
    Ident(Ident),
    Destructure(Destructure),
}

#[derive(Debug, Clone, Serialize)]
pub struct VariableDecleration {
    is_const: bool,
    is_static: bool,
    is_mut: bool,
    ident: VarIdentKind,
    ty: Option<Ty>,
    body: Stmt,
}

impl VariableDecleration {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = Ident::parser().boxed();
        let destructure = Destructure::parser().boxed();
        let ty = Ty::parser(stmt.clone()).boxed();
        let block = BlockStmt::parser(stmt.clone()).boxed();
        let body = block.clone().map(Stmt::Block).or(stmt.clone());

        choice((just(Token::Let), just(Token::Const), just(Token::Static)))
            .then(just(Token::Mut).or_not())
            .then(choice((
                destructure.clone().map(VarIdentKind::Destructure),
                ident.clone().map(VarIdentKind::Ident),
            )))
            .then(just(Token::Colon).ignore_then(ty).or_not())
            .then_ignore(just(Token::Assign))
            .then(body.clone())
            .map(
                |((((decl_prefix, mut_kw), ident), ty), body)| VariableDecleration {
                    is_const: decl_prefix == Token::Const,
                    is_static: decl_prefix == Token::Static,
                    is_mut: mut_kw.is_some(),
                    ident,
                    ty,
                    body,
                },
            )
            .labelled("Variable Decleration")
    }
}
