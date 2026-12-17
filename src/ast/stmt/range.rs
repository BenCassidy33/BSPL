use chumsky::prelude::*;
use either::Either;
use serde::Serialize;

use crate::{
    ast::{ident::Ident, Token},
    number::Number,
};

#[derive(Debug, Clone, Serialize)]
pub struct RangeStmt {
    lower: Option<Either<Ident, Number>>,
    upper: Option<Either<Ident, Number>>,

    upper_inclusive: bool,
}

impl RangeStmt {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let ident = Ident::parser().boxed();
        let number = Number::parser().boxed();

        let ident_or_number = choice((ident.map(Either::Left), number.map(Either::Right)));

        ident_or_number
            .clone()
            .or_not()
            .then(choice((
                just(Token::Range).to(false),
                just(Token::RangeInclusive).to(true),
            )))
            .then(ident_or_number.or_not())
            .map(|((lower, upper_inclusive), upper)| Self {
                lower,
                upper,

                upper_inclusive,
            })
    }
}
