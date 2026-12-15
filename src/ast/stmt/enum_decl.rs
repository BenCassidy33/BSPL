use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{
    Ident, Stmt, Visibility,
    generic_decl::{self, GenericDecl},
    token::Token,
    ty_decl::Ty,
};

#[derive(Debug, Clone, Serialize)]
pub struct EnumMember {
    ident: Ident,
    tagged_type: Option<Ty>,
}

impl EnumMember {
    pub fn parser<'src>()
    -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> + 'src {
        let ident = Ident::parser().boxed();
        let ty = Ty::parser().boxed();

        ident
            .then(
                ty.delimited_by(just(Token::ParenOpen), just(Token::ParenClose))
                    .or_not(),
            )
            .try_map(|(ident, ty), span| match ident {
                Ident::Ident(_) => Ok(Self {
                    ident,
                    tagged_type: ty,
                }),
                _ => Err(Rich::custom(span, "Expected Ident, found Path")),
            })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct EnumDecl {
    visibility: Visibility,
    ident: Ident,
    generics: Option<GenericDecl>,
    ty_repr: Option<Ty>,
    members: Vec<EnumMember>,
}

impl EnumDecl {
    pub fn parser<'src>()
    -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> + 'src {
        let ident = Ident::parser();
        let enum_member = EnumMember::parser();
        let generic_decl = GenericDecl::parser();

        Visibility::parser()
            .or_not()
            .then_ignore(just(Token::Enum))
            .then(ident)
            .then(
                generic_decl
                    .delimited_by(just(Token::CaretOpen), just(Token::CaretClose))
                    .or_not(),
            )
            .then(just(Token::Colon).ignore_then(Ty::parser()).or_not())
            .then(
                enum_member
                    .separated_by(just(Token::Comma))
                    .collect::<Vec<_>>()
                    .delimited_by(just(Token::BraceOpen), just(Token::BraceClose)),
            )
            .map(|((((vis, ident), generics), ty_repr), members)| Self {
                visibility: vis.unwrap_or_default(),
                ident,
                generics,
                ty_repr,
                members,
            })
    }
}
