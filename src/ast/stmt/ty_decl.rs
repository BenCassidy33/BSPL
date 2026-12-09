use chumsky::prelude::*;

use crate::ast::{Ident, Stmt, Token};

#[derive(Debug, Clone)]
pub struct Ty {
    ty_ident: Ident,
    is_mut: bool,
    is_ref: bool,
    is_ptr: bool,
}

impl Ty {
    pub fn parser<'src>(
        stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = Ident::parser().boxed();

        just(Token::Amp)
            .or(just(Token::Star))
            .or_not()
            .then(just(Token::Mut).or_not())
            .then(ident.clone())
            .map(|((ref_kw, mut_kw), ident)| Ty {
                ty_ident: ident,
                is_mut: mut_kw.is_some(),
                is_ref: ref_kw.as_ref().is_some_and(|kw| *kw == Token::Amp),
                is_ptr: ref_kw.as_ref().is_some_and(|kw| *kw == Token::Star),
            })
    }
}
