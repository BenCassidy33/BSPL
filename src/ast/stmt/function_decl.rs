use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{
    Ident, Stmt, Token, Visibility, block_stmt::BlockStmt, generic_decl::GenericDecl, ty_decl::Ty,
};

#[derive(Debug, Clone, Serialize)]
pub struct SelfRef;

impl SelfRef {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        just(Token::Amp)
            .ignore_then(select! {
                Token::Identifier(name) if name == "self" => name
            })
            .to(SelfRef)
    }
}

#[derive(Debug, Clone, Serialize)]
enum FunctionArgIdent {
    AmpSelf,
    Ident(Ident),
}

#[derive(Debug, Clone, Serialize)]
struct FunctionArg {
    ident: FunctionArgIdent,
    ty: Option<Ty>,
}

impl FunctionArg {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = Ident::parser().boxed();
        let ident_arg = ident
            .clone()
            .then(
                just(Token::Colon)
                    .ignore_then(Ty::parser(stmt.clone()))
                    .or_not(),
            )
            .map(|(ident, ty)| Self {
                ident: FunctionArgIdent::Ident(ident),
                ty,
            });

        let amp_self = SelfRef::parser().map(|_| Self {
            ident: FunctionArgIdent::AmpSelf,
            ty: None,
        });

        choice((amp_self, ident_arg)).labelled("Function Argument")
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FunctionSignature {
    visibility: Visibility,
    ident: Ident,
    is_async: bool,
    generics: Option<GenericDecl>,
    args: Vec<FunctionArg>,
    return_ty: Option<Ty>,
}

impl FunctionSignature {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = Ident::parser().boxed();
        let generics = FunctionArg::parser(stmt.clone()).boxed();

        Visibility::parser()
            .or_not()
            .then(just(Token::Async).or_not())
            .then_ignore(just(Token::Fn))
            .then(Ident::parser())
            .then(GenericDecl::parser(stmt.clone()).or_not())
            .then(choice((
                FunctionArg::parser(stmt.clone())
                    .separated_by(just(Token::Comma))
                    .collect::<Vec<_>>()
                    .delimited_by(just(Token::ParenOpen), just(Token::ParenClose)),
                just(Token::Unit).to(Vec::new()),
            )))
            .then(
                just(Token::Colon)
                    .ignore_then(Ty::parser(stmt.clone()))
                    .or_not(),
            )
            .map(
                |(((((visibility, is_async), ident), generics), args), return_ty)| Self {
                    visibility: visibility.unwrap_or_default(),
                    is_async: is_async.is_some(),
                    ident,
                    generics,
                    args,
                    return_ty,
                },
            )
            .labelled("Function Signature")
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FunctionDecl {
    signature: FunctionSignature,
    body: BlockStmt,
}

impl FunctionDecl {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        FunctionSignature::parser(stmt.clone())
            .then(BlockStmt::parser(stmt.clone()))
            .map(|(signature, body)| Self { signature, body })
            .labelled("Function Decleration")
    }
}
