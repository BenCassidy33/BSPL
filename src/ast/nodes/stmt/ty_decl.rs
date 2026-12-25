use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{nodes::{GenericDecl, IdentOrPath, expr::Expr}, token::Token};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum TyIdent {
    Builtin(Token),
    IdentOrPath(IdentOrPath),
    SelfTy,
}

impl TyIdent {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident_or_path = IdentOrPath::parser().map(Self::IdentOrPath);
        let self_ty = just(Token::SelfType).map(|_| Self::SelfTy);

        let builtin = select! {
            Token::Unit => Self::Builtin(Token::Unit),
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

        choice((self_ty, builtin, ident_or_path))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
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

#[derive(Debug, Default, Clone, PartialEq, Serialize)]
pub enum TyMutability {
    #[default]
    Const,
    Mut,
}

impl TyMutability {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        select! {
            Token::Const => Self::Const,
            Token::Mut => Self::Mut
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Ty {
    Ty {
        ty_ident: TyIdent,
        generic_bounds: Option<GenericDecl>,
    },

    Ref {
        ty: Box<Ty>,
        mutability: TyMutability,
    },

    Ptr {
        ty: Box<Ty>,
        mutability: TyMutability,
    },

    Array {
        ty: Box<Ty>,
        size: Option<Expr>,
    },

    TupleTy {
        parts: Vec<(TyMutability, Ty)>,
    },

    SimpleUnion(Vec<Ty>),
    Callback(Box<CallbackTy>),
}

impl Ty {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        recursive(|ty| {
            let ty = ty.boxed();
            let ty_ident = TyIdent::parser().boxed();
            let generic_decl = GenericDecl::parser().boxed();
            let ty_mut = TyMutability::parser().boxed();
            let expr = Expr::parser().boxed();

            let callback = CallbackTy::parser(ty.clone())
                .boxed()
                .map(|cb| Self::Callback(Box::new(cb)));

            let base = ty_ident
                .then(generic_decl.or_not())
                .map(|(ty_ident, generic_bounds)| Ty::Ty {
                    ty_ident,
                    generic_bounds,
                });

            let primary = choice((callback, base)).boxed();
            let array_suffix = choice((
                expr.clone()
                    .map(Some)
                    .delimited_by(just(Token::BracketOpen), just(Token::BracketClose)),
                just(Token::BracketOpen)
                    .then(just(Token::BracketClose))
                    .to(None),
            ));

            let simple_union = primary
                .clone()
                .separated_by(just(Token::Pipe))
                .at_least(2)
                .collect::<Vec<_>>()
                .map(Self::SimpleUnion);

            let array = primary
                .clone()
                .then(array_suffix)
                .map(|(ty, size)| Self::Array {
                    ty: Box::new(ty),
                    size,
                });

            let tuple_part = ty_mut
                .clone()
                .or_not()
                .then(primary.clone())
                .map(|(ty_mut, ty)| (ty_mut.unwrap_or_default(), ty));

            let tuple = tuple_part
                .clone()
                .separated_by(just(Token::Comma))
                .collect::<Vec<_>>()
                .delimited_by(just(Token::ParenOpen), just(Token::ParenClose))
                .map(|parts| Self::TupleTy { parts });

            let ty_ref = just(Token::Amp)
                .ignore_then(ty_mut.clone().or_not())
                .then(ty.clone())
                .map(|(mutability, ty)| Self::Ref {
                    ty: Box::new(ty),
                    mutability: mutability.unwrap_or_default(),
                });

            let ptr = just(Token::Star)
                .ignore_then(ty_mut.clone().or_not())
                .then(ty.clone())
                .map(|(mutability, ty)| Self::Ptr {
                    ty: Box::new(ty),
                    mutability: mutability.unwrap_or_default(),
                });

            choice((simple_union, ty_ref, ptr, array, tuple, primary))
        })
    }
}
