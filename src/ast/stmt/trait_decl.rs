use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{Ident, Stmt, Token, function_decl::FunctionSignature, generic_decl::GenericDecl};

#[derive(Debug, Clone, Serialize)]
pub struct TraitDecl {
    ident: Ident,
    generics: Option<GenericDecl>,
    signatures: Vec<FunctionSignature>,
}

impl TraitDecl {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> + 'src {
        let ident = Ident::parser().boxed();
        let generics = GenericDecl::parser(stmt.clone()).boxed();
        let func_sig = FunctionSignature::parser(stmt.clone()).boxed();

        just(Token::Trait)
            .ignore_then(ident.clone())
            .then(generics.clone().or_not())
            .then(
                func_sig
                    .clone()
                    .repeated()
                    .collect::<Vec<_>>()
                    .delimited_by(just(Token::BraceOpen), just(Token::BraceClose)),
            )
            .map(|((ident, generics), sigs)| Self {
                ident,
                generics,
                signatures: sigs,
            })
            .labelled("Trait Decleration")
    }
}
