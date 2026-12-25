//TODO: Add use of '...' to ignore parts of a structure

use chumsky::prelude::*;
use either::Either;
use serde::Serialize;

use crate::ast::{
    Token,
    nodes::{Ident, TyIdent},
};

#[derive(Debug, Clone, Serialize)]
pub struct StructDestructPart {
    new_ident: TyIdent,
    struct_member_ident: Option<Either<Destructure, TyIdent>>,
}

impl StructDestructPart {
    pub fn parser<'src>(
        destruct: impl Parser<'src, &'src [Token], Destructure, extra::Err<Rich<'src, Token>>>
        + Clone
        + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = TyIdent::parser().boxed();

        let multi_part = ident
            .clone()
            .then_ignore(just(Token::Colon))
            .then(choice((
                destruct.map(Either::Left),
                ident.clone().map(Either::Right),
            )))
            .map(|(ni, smi)| Self {
                new_ident: ni,
                struct_member_ident: Some(smi),
            });

        let single_part = ident.clone().map(|ident| Self {
            new_ident: ident,
            struct_member_ident: None,
        });

        choice((multi_part, single_part)).labelled("Structure Destructure Part")
    }
}

#[derive(Debug, Clone, Serialize)]
pub enum DestructPart {
    Ident(Ident),
    Destruct(Destructure),
    Rest,
}

impl DestructPart {
    pub fn parser<'src>(
        destruct: impl Parser<'src, &'src [Token], Destructure, extra::Err<Rich<'src, Token>>>
        + Clone
        + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        choice((
            Ident::parser().map(Self::Ident),
            destruct.map(Self::Destruct),
        ))
        .labelled("Destructure Part")
    }
}

#[derive(Debug, Clone, Serialize)]
pub enum Destructure {
    Struct {
        struct_ident: Ident,
        parts: Vec<StructDestructPart>,
    },

    TupleStruct {
        struct_ident: Ident,
        parts: Vec<StructDestructPart>,
    },

    Tuple(Vec<DestructPart>),
    Array(Vec<DestructPart>),
}

impl Destructure {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        recursive(|destruct| {
            let ident = Ident::parser().boxed();
            let sdp = StructDestructPart::parser(destruct.clone()).boxed();
            let tdp = DestructPart::parser(destruct.clone()).boxed();

            let struct_destruct = ident
                .clone()
                .then(
                    sdp.clone()
                        .separated_by(just(Token::Comma))
                        .collect::<Vec<_>>()
                        .delimited_by(just(Token::BraceOpen), just(Token::BraceClose)),
                )
                .map(|(struct_ident, parts)| Self::Struct {
                    struct_ident,
                    parts,
                })
                .labelled("Struct Destructure");

            let _tuple_struct_destruct = ident
                .clone()
                .then(
                    sdp.separated_by(just(Token::Comma))
                        .collect::<Vec<_>>()
                        .delimited_by(just(Token::ParenOpen), just(Token::ParenClose)),
                )
                .map(|(struct_ident, parts)| Self::TupleStruct {
                    struct_ident,
                    parts,
                })
                .labelled("Tuple Struct Destructure");

            let tuple_destruct = tdp
                .clone()
                .separated_by(just(Token::Comma))
                .collect::<Vec<_>>()
                .delimited_by(just(Token::ParenOpen), just(Token::ParenClose))
                .map(Self::Tuple)
                .labelled("Tuple Destructure");

            let array_destruct = tdp
                .clone()
                .separated_by(just(Token::Comma))
                .collect::<Vec<_>>()
                .delimited_by(just(Token::BraceOpen), just(Token::BracketClose))
                .map(Self::Tuple)
                .labelled("Array Destructure");

            choice((struct_destruct, array_destruct, tuple_destruct)).labelled("Destructure")
        })
    }
}
