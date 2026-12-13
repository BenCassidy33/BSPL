use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{
    Ident, Stmt, Token, block_stmt::BlockStmt, generic_decl::GenericDecl, ty_decl::Ty,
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
    ident: Ident,
    generics: Option<GenericDecl>,
    args: Option<Vec<FunctionArg>>,
    return_ty: Option<Ty>,
}

impl FunctionSignature {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = Ident::parser().boxed();
        let generics = FunctionArg::parser(stmt.clone()).boxed();

        just(Token::Fn)
            .ignore_then(Ident::parser())
            .then(GenericDecl::parser(stmt.clone()).or_not())
            .then(
                FunctionArg::parser(stmt.clone())
                    .separated_by(just(Token::Comma))
                    .collect::<Vec<_>>()
                    .or_not()
                    .delimited_by(just(Token::ParenOpen), just(Token::ParenClose)),
            )
            .then(
                just(Token::Colon)
                    .ignore_then(Ty::parser(stmt.clone()))
                    .or_not(),
            )
            .map(|(((ident, generics), args), return_ty)| Self {
                ident,
                generics,
                args,
                return_ty,
            })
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
