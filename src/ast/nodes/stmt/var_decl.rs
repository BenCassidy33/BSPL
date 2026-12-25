use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{nodes::{BlockStmt, Destructure, Ident, Ty, stmt::Stmt}, token::Token};

#[derive(Debug, Clone, Serialize)]
pub enum VarIdentKind {
    Ident(Ident),
    Destructure(Destructure),
}

#[derive(Debug, Clone, Serialize)]
pub struct VariableDecleration {
    pub is_const: bool,
    pub is_static: bool,
    pub is_mut: bool,
    pub ident: VarIdentKind,
    pub ty: Option<Ty>,
    pub initalizer: Stmt,
}

impl VariableDecleration {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = Ident::parser().boxed();
        let destructure = Destructure::parser().boxed();
        let ty = Ty::parser().boxed();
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
                    initalizer: body,
                },
            )
            .labelled("Variable Decleration")
    }
}
