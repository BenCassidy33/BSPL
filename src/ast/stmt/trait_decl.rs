use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{
    ident::Ident, Token, Visibility, function_decl::FunctionSignature, generic_decl::GenericDecl,
};

#[derive(Debug, Clone, Serialize)]
pub struct TraitDecl {
    visibility: Visibility,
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

        Visibility::parser()
            .or_not()
            .then_ignore(just(Token::Trait))
            .then(ident.clone())
            .then(generics.clone().or_not())
            .then(
                func_sig
                    .clone()
                    .repeated()
                    .collect::<Vec<_>>()
                    .delimited_by(just(Token::BraceOpen), just(Token::BraceClose)),
            )
            .map(|(((visibility, ident), generics), sigs)| Self {
                visibility: visibility.unwrap_or_default(),
                ident,
                generics,
                signatures: sigs,
            })
            .labelled("Trait Decleration")
    }
}
