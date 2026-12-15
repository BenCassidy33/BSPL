use serde::Serialize;

use chumsky::prelude::*;

use crate::ast::{Ident, Token, generic_decl::GenericDecl, ty_decl::Ty};

#[derive(Debug, Clone, Serialize)]
pub struct StructMember {
    ident: Ident,
    ty: Ty,
}

impl StructMember {
    pub fn parser<'src>()
    -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> + 'src {
        let ident = Ident::parser().boxed();
        let ty = Ty::parser().boxed();

        ident
            .then_ignore(just(Token::Colon))
            .then(ty)
            .map(|(ident, ty)| Self { ident, ty })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StructDecl {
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

        just(Token::Struct)
            .ignore_then(ident)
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
            .map(|(ident, generics_and_members)| match generics_and_members {
                Some((generics, members)) => Self {
                    ident,
                    generics,
                    members: Some(members),
                },

                None => Self {
                    ident,
                    generics: None,
                    members: None,
                },
            })
    }
}
