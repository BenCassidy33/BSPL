use std::ops::{Deref, DerefMut};

use chumsky::prelude::*;
use serde::Serialize;

use crate::{
    ast::{Token, nodes::Path},
    number::Number,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Hash)]
pub struct Ident(pub String);

impl Ident {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        select! {
            Token::Identifier(ident) => ident
        }
        .map(Self)
    }
}

impl Deref for Ident {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Ident {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl PartialEq<&str> for Ident {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}
