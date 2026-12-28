use chumsky::{extra::Full, prelude::*};
use serde::Serialize;

use crate::ast::{
    nodes::{
        Atom, Ident,
        expr::{Expr, ExprKind, TryKind},
    },
    token::Token,
};

#[derive(Debug, Clone)]
pub enum PostfixKind {
    FunctionCall(Vec<Expr>),
    Index,
    MemberAccess(bool),
    Try(TryKind),
    Increment,
    Decrement,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub enum Postfix {
    FunctionCall {
        callee: Expr,
        args: Vec<Expr>,
    },

    Index {
        subject: Expr,
        index: Expr,
    },

    MemberAccess {
        subject: Expr,
        target: Expr,
        is_static_access: bool,
    },

    Try(Expr, TryKind),
    Increment(Expr),
    Decrement(Expr),
}

impl Postfix {
    pub fn parser<'src>(
        expr: impl Parser<'src, &'src [Token], Expr, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
        ident: impl Parser<'src, &'src [Token], Ident, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
        atom: impl Parser<'src, &'src [Token], Expr, extra::Full<Rich<'src, Token>, (), ()>> + Clone,
    ) -> impl Parser<'src, &'src [Token], Expr, extra::Err<Rich<'src, Token>>> + Clone {
        let member_access = just(Token::Dot)
            .to(false)
            .or(just(Token::Path).to(true))
            .then(ident.clone().map_with(|ident, extra| Expr {
                kind: ExprKind::Atom(Atom::Identifier(ident)),
                span: extra.span(),
            }))
            .map(|(kind, target)| (PostfixKind::MemberAccess(kind), Some(target)));

        let array_access = expr
            .clone()
            .delimited_by(just(Token::BracketOpen), just(Token::BracketClose))
            .map(|index| (PostfixKind::Index, Some(index)));

        let function_call = expr
            .clone()
            .separated_by(just(Token::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(Token::ParenOpen), just(Token::ParenClose))
            .or(just(Token::Unit).to(Vec::new()))
            .map(|args| (PostfixKind::FunctionCall(args), None));

        let inc = just(Token::Increment).to((PostfixKind::Increment, None));
        let dec = just(Token::Decrement).to((PostfixKind::Decrement, None));

        let ttry = just(Token::Bang)
            .to(TryKind::Result)
            .or(just(Token::QMark).to(TryKind::Option))
            .map(|kind| (PostfixKind::Try(kind), None));

        let postfix_op = choice((function_call, ttry, array_access, member_access, inc, dec));

        atom.clone()
            .foldl_with(postfix_op.repeated(), |subject, op, extra| {
                let postfix = match op {
                    (PostfixKind::FunctionCall(args), None) => Postfix::FunctionCall {
                        callee: subject,
                        args,
                    },
                    (PostfixKind::Index, Some(index)) => Postfix::Index { subject, index },
                    (PostfixKind::MemberAccess(is_static_access), Some(target)) => {
                        Postfix::MemberAccess {
                            subject,
                            target,
                            is_static_access,
                        }
                    }
                    (PostfixKind::Try(try_kind), None) => Postfix::Try(subject, try_kind),
                    (PostfixKind::Increment, None) => Postfix::Increment(subject),
                    (PostfixKind::Decrement, None) => Postfix::Decrement(subject),

                    _ => unreachable!(),
                };

                Expr {
                    kind: ExprKind::Postfix(Box::new(postfix)),
                    span: extra.span(),
                }
            })
    }
}
