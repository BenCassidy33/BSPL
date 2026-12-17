use chumsky::prelude::*;
use serde::Serialize;

use crate::{ast::Token, number::Number};

#[derive(Debug, Clone, PartialEq, Serialize, Hash)]
pub enum Ident {
    Ident(String),
    Path(Vec<String>),
}

impl Ident {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        select! {
            Token::Identifier(ident) => ident
        }
        .separated_by(just(Token::Path))
        .at_least(1)
        .collect::<Vec<_>>()
        .map(|mut path| {
            if path.len() == 1 {
                Self::Ident(path.pop().unwrap())
            } else {
                Self::Path(path)
            }
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub enum Expr {
    Identifier(Ident),
    NumberLiteral(Number),
    StringLiteral(String),
    CharLiteral(char),

    UnaryOp(Box<UnaryOp>),
    BinaryOp(Box<BinaryOp>),
    Equality(Box<Equality>),
    Postfix(Box<Postfix>),
}

impl Expr {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        recursive(|expr| {
            let grouped = expr
                .clone()
                .delimited_by(just(Token::ParenOpen), just(Token::ParenClose));

            let ident = Ident::parser().boxed();

            let atom = choice((
                ident.clone().map(Self::Identifier),
                select! {
                    Token::IntegerLiteral(lit) => Self::NumberLiteral(Number::Int(lit)),
                    Token::FloatLiteral(lit) => Self::NumberLiteral(Number::Float(lit)),
                    Token::StringLiteral(lit) => Self::StringLiteral(lit),
                    Token::CharLiteral(lit) => Self::CharLiteral(lit)
                },
                grouped.clone(),
            ));

            let postfix = {
                let member_access = just(Token::Dot)
                    .to(false)
                    .or(just(Token::Path).to(true))
                    .then(ident.clone().map(Self::Identifier))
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

                let postfix_op =
                    choice((function_call, ttry, array_access, member_access, inc, dec));

                atom.clone().foldl(postfix_op.repeated(), |subject, op| {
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

                    Self::Postfix(Box::new(postfix))
                })
            };

            // TODO: Fix This:
            let equality = atom
                .clone()
                .then(choice((
                    just(Token::Equals).to(EqualityOp::Eq),
                    just(Token::NotEquals).to(EqualityOp::NotEq),
                    just(Token::CaretOpen).to(EqualityOp::LessThan),
                    just(Token::CaretClose).to(EqualityOp::GreaterThan),
                    just(Token::LtEquals).to(EqualityOp::LessThanEq),
                    just(Token::FatArrow).to(EqualityOp::GreaterThanEq),
                )))
                .then(expr.clone())
                .map(|((left, op), right)| Expr::Equality(Box::new(Equality { op, left, right })));

            let unary = choice((
                just(Token::Minus).to(0),
                just(Token::Bang).to(1),
                just(Token::Star).to(2),
                just(Token::Amp).to(3),
            ))
            .then(postfix.clone().or(atom.clone()))
            .map(|(op, expr)| {
                Expr::UnaryOp(Box::new(match op {
                    0 => UnaryOp::Negate(expr),
                    1 => UnaryOp::Not(expr),
                    2 => UnaryOp::Deref(expr),
                    3 => UnaryOp::Ref(expr),

                    _ => unreachable!(),
                }))
            });

            let binary = {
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
                        Self::BinaryOp(Box::new(BinaryOp { op, left, right }))
                    })
            };

            choice((equality, binary, unary, postfix, atom))
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub enum UnaryOp {
    Not(Expr),
    Negate(Expr),
    Deref(Expr),
    Ref(Expr),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
enum BinOp {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TryKind {
    Result,
    Option,
}

#[derive(Debug, Clone)]
pub enum PostfixKind {
    FunctionCall(Vec<Expr>),
    Index,
    MemberAccess(bool),
    Try(TryKind),
    Increment,
    Decrement,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum EqualityOp {
    Eq,
    NotEq,
    LessThan,
    GreaterThan,
    LessThanEq,
    GreaterThanEq,
}

#[derive(Debug, Clone, Serialize)]
pub struct Equality {
    op: EqualityOp,
    left: Expr,
    right: Expr,
}

#[derive(Debug, Clone, Serialize)]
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
