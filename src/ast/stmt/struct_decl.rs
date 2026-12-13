use either::Either;
use serde::Serialize;

use chumsky::prelude::*;

use crate::ast::{
    Ident, Stmt, Token, function_decl::FunctionDecl, generic_decl::GenericDecl,
    trait_decl::TraitDecl, ty_decl::Ty,
};

#[derive(Debug, Clone, Serialize)]
pub struct StructMember {
    ident: Ident,
    ty: Ty,
}

impl StructMember {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> + 'src {
        let ident = Ident::parser().boxed();
        let ty = Ty::parser(stmt.clone()).boxed();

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
    members: Vec<StructMember>,
    funcs: Vec<FunctionDecl>,
}

impl StructDecl {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> + 'src {
        let ident = Ident::parser().boxed();
        let generic_decl = GenericDecl::parser(stmt.clone()).boxed();
        let struct_member = StructMember::parser(stmt.clone()).boxed();
        let func_decl = FunctionDecl::parser(stmt.clone()).boxed();

        let struct_member_or_func_decl = choice((
            func_decl.clone().map(Either::Left),
            struct_member.clone().map(Either::Right),
        ));

        just(Token::Struct)
            .ignore_then(ident)
            .then(generic_decl.or_not())
            .then(
                struct_member_or_func_decl
                    .repeated()
                    .collect::<Vec<_>>()
                    .delimited_by(just(Token::BraceOpen), just(Token::BraceClose)),
            )
            .map(|((ident, generics), members)| {
                let (funcs, members): (Vec<FunctionDecl>, Vec<StructMember>) =
                    members.into_iter().fold(
                        (Vec::new(), Vec::new()),
                        |(mut funcs, mut members), item| {
                            match item {
                                Either::Left(func) => funcs.push(func),
                                Either::Right(member) => members.push(member),
                            }

                            (funcs, members)
                        },
                    );

                Self {
                    ident,
                    generics,
                    members,
                    funcs,
                }
            })
    }
}
