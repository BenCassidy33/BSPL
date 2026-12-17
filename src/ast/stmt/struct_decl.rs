use serde::Serialize;

use chumsky::prelude::*;

use crate::ast::{ident::Ident, Token, Visibility, generic_decl::GenericDecl, ty_decl::Ty};

#[derive(Debug, Clone, Serialize)]
pub struct StructMember {
    visibility: Visibility,
    ident: Ident,
    ty: Ty,
}

impl StructMember {
    pub fn parser<'src>()
    -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> + 'src {
        let ident = Ident::parser().boxed();
        let ty = Ty::parser().boxed();

        Visibility::parser()
            .or_not()
            .then(ident)
            .then_ignore(just(Token::Colon))
            .then(ty)
            .map(|((visibility, ident), ty)| Self {
                visibility: visibility.unwrap_or_default(),
                ident,
                ty,
            })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StructDecl {
    visibility: Visibility,
    ident: Ident,
    generics: Option<GenericDecl>,
    members: Option<Vec<StructMember>>,
}

impl StructDecl {
    pub fn parser<'src>()
    -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> + 'src {
        let ident = Ident::parser().boxed();
        let generic_decl = GenericDecl::parser().boxed();
        let struct_member = StructMember::parser().boxed();

        Visibility::parser()
            .or_not()
            .then_ignore(just(Token::Struct))
            .then(ident)
            .then(choice((
                generic_decl
                    .or_not()
                    .then(
                        struct_member
                            .separated_by(just(Token::Comma))
                            .collect::<Vec<_>>()
                            .delimited_by(just(Token::BraceOpen), just(Token::BraceClose)),
                    )
                    .map(Some),
                just(Token::SemiColon).or_not().to(None),
            )))
            .map(
                |((visibility, ident), generics_and_members)| match generics_and_members {
                    Some((generics, members)) => Self {
                        visibility: visibility.unwrap_or_default(),
                        ident,
                        generics,
                        members: Some(members),
                    },

                    None => Self {
                        visibility: visibility.unwrap_or_default(),
                        ident,
                        generics: None,
                        members: None,
                    },
                },
            )
    }
}
