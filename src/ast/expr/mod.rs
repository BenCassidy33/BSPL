pub mod atom;
pub mod binary_op;
pub mod equality;
pub mod ident;
pub mod postfix;
pub mod unary_op;
pub mod path;
pub mod ident_or_path;

use std::process::id;

use chumsky::prelude::*;
use serde::Serialize;

use crate::{
    ast::{
        Token, atom::Atom, binary_op::BinaryOp, equality::Equality, ident::Ident, postfix::Postfix,
        unary_op::UnaryOp,
    },
    number::Number,
};

#[derive(Debug, Clone, Serialize)]
pub enum Expr {
    Atom(Atom),
    UnaryOp(Box<UnaryOp>),
    BinaryOp(Box<BinaryOp>),
    Equality(Box<Equality>),
    Postfix(Box<Postfix>),
}

impl Expr {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        recursive(|expr| {
            let ident = Ident::parser().boxed();
            let atom = Atom::parser(expr.clone(), ident.clone()).boxed();

            let postfix = Postfix::parser(expr.clone(), ident.clone(), atom.clone());
            let equality = Equality::parser(expr.clone(), atom.clone());
            let unary = UnaryOp::parser(expr.clone(), atom.clone(), postfix.clone());
            let binary =
                BinaryOp::parser(expr.clone(), unary.clone(), atom.clone(), postfix.clone());

            choice((equality, binary, unary, postfix, atom))
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TryKind {
    Result,
    Option,
}
