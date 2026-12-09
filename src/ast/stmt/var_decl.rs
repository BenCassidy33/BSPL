use chumsky::prelude::*;

use crate::ast::{Ident, Stmt, Token, block_stmt::BlockStmt, ty_decl::Ty};

#[derive(Debug, Clone)]
pub struct VariableDecleration {
    is_const: bool,
    is_static: bool,
    is_mut: bool,
    ident: Ident,
    ty: Option<Ty>,
    body: Stmt,
}

impl VariableDecleration {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = Ident::parser().boxed();
        let ty = Ty::parser(stmt.clone()).boxed();
        let block = BlockStmt::parser(stmt.clone()).boxed();
        let body = block.clone().map(Stmt::Block).or(stmt.clone());

        choice((just(Token::Let), just(Token::Const), just(Token::Static)))
            .then(just(Token::Mut).or_not())
            .then(ident.clone())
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
    }
}
