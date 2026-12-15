use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{Ident, Token, function_decl::FunctionSignature, generic_decl::GenericDecl};

#[derive(Debug, Clone, Serialize)]
pub struct TraitDecl {
    ident: Ident,
    generics: Option<GenericDecl>,
    signatures: Vec<FunctionSignature>,
}

impl TraitDecl {
    pub fn parser<'src>()
    -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> + 'src {
        let ident = Ident::parser().boxed();
        let generics = GenericDecl::parser().boxed();
        let func_sig = FunctionSignature::parser().boxed();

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
