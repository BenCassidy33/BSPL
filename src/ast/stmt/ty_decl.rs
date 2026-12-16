use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{Ident, Token, generic_decl::GenericDecl};

#[derive(Debug, Clone, Serialize)]
pub enum TyIdent {
    Builtin(Token),
    Ident(Ident),
    SelfTy,
}

impl TyIdent {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = Ident::parser().map(Self::Ident);
        let self_ty = just(Token::SelfType).map(|_| Self::SelfTy);

        let builtin = select! {
            Token::Bool => Self::Builtin(Token::Bool),
            Token::String => Self::Builtin(Token::String),
            Token::Char => Self::Builtin(Token::Char),
            Token::NativePointer => Self::Builtin(Token::NativePointer),
            Token::Int => Self::Builtin(Token::Int),
            Token::Uint => Self::Builtin(Token::Uint),
            Token::Float => Self::Builtin(Token::Float),

            Token::Int8 => Self::Builtin(Token::Int8),
            Token::Int16 => Self::Builtin(Token::Int16),
            Token::Int32 => Self::Builtin(Token::Int32),
            Token::Int64 => Self::Builtin(Token::Int64),
            Token::Int128 => Self::Builtin(Token::Int128),
            Token::UInt8 => Self::Builtin(Token::UInt8),
            Token::UInt16 => Self::Builtin(Token::UInt16),
            Token::UInt32 => Self::Builtin(Token::UInt32),
            Token::UInt64 => Self::Builtin(Token::UInt64),
            Token::UInt128 => Self::Builtin(Token::UInt128),
            Token::Float32 => Self::Builtin(Token::Float32),
            Token::Float64 => Self::Builtin(Token::Float64),
        };

        choice((self_ty, builtin, ident))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CallbackTy {
    is_async: bool,
    generics: Option<GenericDecl>,
    args: Vec<Ty>,
    return_ty: Option<Ty>,
}

impl CallbackTy {
    pub fn parser<'src>(
        ty: impl Parser<'src, &'src [Token], Ty, extra::Err<Rich<'src, Token>>> + Clone,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let generic_decl = GenericDecl::parser().boxed();

        just(Token::Async)
            .or_not()
            .then_ignore(just(Token::Fn))
            .then(
                generic_decl
                    .delimited_by(just(Token::CaretOpen), just(Token::CaretClose))
                    .or_not(),
            )
            .then(choice((
                ty.clone()
                    .separated_by(just(Token::Comma))
                    .collect::<Vec<_>>()
                    .delimited_by(just(Token::ParenOpen), just(Token::ParenClose)),
                just(Token::Unit).to(Vec::new()),
            )))
            .then(just(Token::Colon).ignore_then(ty).or_not())
            .map(|(((is_async, generics), args), return_ty)| Self {
                is_async: is_async.is_some(),
                generics,
                args,
                return_ty,
            })
    }
}

#[derive(Debug, Clone, Serialize)]
pub enum Ty {
    Ty {
        ty_ident: TyIdent,
        generic_bounds: Option<GenericDecl>,

        is_mut: bool,
        is_ref: bool,
        is_ptr: bool,
        is_array: bool,
    },

    Callback(Box<CallbackTy>),
}

impl Ty {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        recursive(|ty| {
            let ty = ty.boxed();
            let ty_ident = TyIdent::parser().boxed();
            let generic_decl = GenericDecl::parser().boxed();

            let callback = CallbackTy::parser(ty)
                .boxed()
                .map(|cb| Self::Callback(Box::new(cb)));

            let ty = just(Token::Amp)
                .or(just(Token::Star))
                .or_not()
                .then(just(Token::Mut).or_not())
                .then(ty_ident)
                .then(generic_decl.or_not())
                .then(
                    just(Token::BracketOpen)
                        .then(just(Token::BracketClose))
                        .or_not(),
                )
                .map(|((((ref_kw, mut_kw), ident), generic), array)| Ty::Ty {
                    ty_ident: ident,
                    is_mut: mut_kw.is_some(),
                    is_ref: ref_kw.as_ref().is_some_and(|kw| *kw == Token::Amp),
                    is_ptr: ref_kw.as_ref().is_some_and(|kw| *kw == Token::Star),
                    is_array: array.is_some(),
                    generic_bounds: generic,
                });

            choice((callback, ty))
        })
    }
}
