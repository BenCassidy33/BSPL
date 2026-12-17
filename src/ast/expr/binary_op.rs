use chumsky::{extra::Full, prelude::*};
use serde::Serialize;

use crate::ast::{Expr, atom::Atom, ident::Ident, postfix, token::Token};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum BinOp {
    Exp,
    Mod,
    Mult,
    Div,
    Add,
    Sub,
    And,
    Or,
    Xor,
    Nand,
    Nor,
    Xnor,
}

#[derive(Debug, Clone, Serialize)]
pub struct BinaryOp {
    op: BinOp,
    left: Expr,
    right: Expr,
}

impl BinaryOp {
    pub fn parser<'src>(
        expr: impl Parser<'src, &'src [Token], Expr, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
        atom: impl Parser<'src, &'src [Token], Expr, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
        postfix: impl Parser<'src, &'src [Token], Expr, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
        unary: impl Parser<'src, &'src [Token], Expr, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
    ) -> impl Parser<'src, &'src [Token], Expr, extra::Err<Rich<'src, Token>>> + Clone {
        let bin_op = select! {
            Token::Exp => BinOp::Exp,
            Token::Mod => BinOp::Mod,
            Token::Star => BinOp::Mult,
            Token::Slash => BinOp::Div,
            Token::Plus => BinOp::Add,
            Token::Minus => BinOp::Sub,

            Token::And => BinOp::And,
            Token::Or => BinOp::Or,
            Token::Xor => BinOp::Xor,
            Token::Nand => BinOp::Nand,
            Token::Nor => BinOp::Nor,
            Token::Xnor => BinOp::Xnor,
        };

        choice((unary.clone(), postfix.clone(), atom.clone()))
            .foldl(bin_op.then(expr.clone()).repeated(), |left, (op, right)| {
                Expr::BinaryOp(Box::new(BinaryOp { op, left, right }))
            })
    }
}
