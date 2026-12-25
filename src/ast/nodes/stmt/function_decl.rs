use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{nodes::{BlockStmt, GenericDecl, Ident, IdentOrPath, Ty, stmt::{Stmt, Visibility}}, token::Token};

#[derive(Debug, Clone, Serialize)]
pub struct SelfRef {
    pub is_mut: bool,
}

impl SelfRef {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        just(Token::Amp)
            .ignore_then(just(Token::Mut).or_not())
            .then_ignore(select! {
                Token::Identifier(name) if name == "self" => name
            })
            .map(|is_mut| SelfRef {
                is_mut: is_mut.is_some(),
            })
    }
}

#[derive(Debug, Clone, Serialize)]
enum FunctionArgIdent {
    AmpSelf { is_mut: bool },
    Ident(Ident),
}

#[derive(Debug, Clone, Serialize)]
struct FunctionArg {
    pub ident: FunctionArgIdent,
    pub ty: Option<Ty>,
    pub is_variadic: bool,
}

impl FunctionArg {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = Ident::parser().boxed();
        let ident_arg = just(Token::TrippleDots)
            .or_not()
            .then(ident)
            .clone()
            .then(just(Token::Colon).ignore_then(Ty::parser()).or_not())
            .map(|((dots, ident), ty)| Self {
                is_variadic: dots.is_some(),
                ident: FunctionArgIdent::Ident(ident),
                ty,
            });

        let amp_self = SelfRef::parser().map(|self_ref| Self {
            is_variadic: false,
            ident: FunctionArgIdent::AmpSelf {
                is_mut: self_ref.is_mut,
            },
            ty: None,
        });

        choice((amp_self, ident_arg)).labelled("Function Argument")
    }
}

#[derive(Debug, Clone, Serialize)]
pub enum FunctionSignatureIdent {
    Anonymous,
    Ident(IdentOrPath),
}

impl FunctionSignatureIdent {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        IdentOrPath::parser().or_not().map(|ident| match ident {
            Some(ident) => Self::Ident(ident),
            None => Self::Anonymous,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FunctionSignature {
    pub visibility: Visibility,
    pub ident: FunctionSignatureIdent,
    pub is_async: bool,
    pub generics: Option<GenericDecl>,
    pub args: Vec<FunctionArg>,
    pub return_ty: Option<Ty>,
}

impl FunctionSignature {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let _ident = Ident::parser().boxed();
        let _generics = FunctionArg::parser().boxed();

        Visibility::parser()
            .or_not()
            .then(just(Token::Async).or_not())
            .then_ignore(just(Token::Fn))
            .then(FunctionSignatureIdent::parser())
            .then(GenericDecl::parser().or_not())
            .then(choice((
                FunctionArg::parser()
                    .separated_by(just(Token::Comma))
                    .collect::<Vec<_>>()
                    .delimited_by(just(Token::ParenOpen), just(Token::ParenClose)),
                just(Token::Unit).to(Vec::new()),
            )))
            .then(just(Token::Colon).ignore_then(Ty::parser()).or_not())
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
    pub signature: FunctionSignature,
    pub body: BlockStmt,
}

impl FunctionDecl {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        FunctionSignature::parser()
            .then(BlockStmt::parser(stmt.clone()))
            .map(|(signature, body)| Self { signature, body })
            .labelled("Function Decleration")
    }
}
