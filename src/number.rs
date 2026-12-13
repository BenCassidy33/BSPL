use crate::ast::Token;
use chumsky::prelude::*;

#[derive(Debug, Clone, Copy)]
pub enum Number {
    Int(u128),
    Float(f64),
}

impl Number {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        select! {
            Token::IntegerLiteral(lit) => Self::Int(lit),
            Token::FloatLiteral(lit) => Self::Float(lit)
        }
    }
}

macro_rules! impl_from_number {
    ($($ty:ty => $var:ident),* $(,)?) => {
        $(
            impl From<$ty> for Number {
                fn from(value: $ty) -> Self {
                    Self::$var(value.into())
                }
            }
        )*
    };
}

impl_from_number! {
    u8 => Int,
    u16 => Int,
    u32 => Int,
    u64 => Int,
    u128 => Int,

    f32 => Float,
    f64 => Float,
}
