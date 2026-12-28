use chumsky::span::SimpleSpan;
use serde::Serialize;

use crate::{
    ast::{
        hir::{
            HirCtx,
            symbol::{HirLocal, LocalId},
        },
        nodes::{
            Atom, BinOp, BinaryOp, EqualityOp, Postfix, UnaryOp,
            expr::{Expr, ExprKind, TryKind},
        },
    },
    number::Number,
};

#[derive(Debug, Serialize)]
pub struct HirExpr {
    pub kind: HirExprKind,
    pub span: SimpleSpan,
}

impl HirExpr {
    pub fn from_ast_expr(expr: Expr, ctx: &mut HirCtx) -> Self {
        let kind = match expr.kind {
            ExprKind::Atom(atom) => match atom {
                Atom::NumberLiteral(number) => HirExprKind::NumberLiteral(number),
                Atom::StringLiteral(s) => HirExprKind::StringLiteral(s),
                Atom::CharLiteral(c) => HirExprKind::CharLiteral(c),
                Atom::Grouped(expr) => return HirExpr::from_ast_expr(*expr, ctx),
                Atom::Identifier(ident) => {
                    match ctx.symbols.locals.iter().find(|lcl| lcl.ident == ident) {
                        Some(hir_local) => HirExprKind::Local(hir_local.id),
                        None => {
                            let id = ctx.symbols.next_local_id();
                            let local = HirLocal { id, ident };

                            ctx.symbols.push_local(local);
                            HirExprKind::Local(id)
                        }
                    }
                }
            },

            ExprKind::UnaryOp(unary_op) => match *unary_op {
                UnaryOp::Not(expr) => HirExprKind::Unary {
                    op: HirUnaryOp::Not,
                    expr: Box::new(HirExpr::from_ast_expr(expr, ctx)),
                },

                UnaryOp::Negate(expr) => HirExprKind::Unary {
                    op: HirUnaryOp::Negate,
                    expr: Box::new(HirExpr::from_ast_expr(expr, ctx)),
                },

                UnaryOp::Deref(expr) => HirExprKind::Unary {
                    op: HirUnaryOp::Deref,
                    expr: Box::new(HirExpr::from_ast_expr(expr, ctx)),
                },

                UnaryOp::Ref(expr) => HirExprKind::Unary {
                    op: HirUnaryOp::Ref,
                    expr: Box::new(HirExpr::from_ast_expr(expr, ctx)),
                },
            },

            ExprKind::BinaryOp(binary_op) => HirExprKind::Binary {
                lhs: Box::new(HirExpr::from_ast_expr(binary_op.left, ctx)),
                op: binary_op.op,
                rhs: Box::new(HirExpr::from_ast_expr(binary_op.right, ctx)),
            },

            ExprKind::Equality(equality) => HirExprKind::Equality {
                lhs: Box::new(HirExpr::from_ast_expr(equality.left, ctx)),
                op: equality.op,
                rhs: Box::new(HirExpr::from_ast_expr(equality.right, ctx)),
            },

            ExprKind::Postfix(postfix) => {
                HirExprKind::Postfix(HirPostfix::from_ast_postfix(*postfix, ctx))
            }
        };

        Self {
            kind,
            span: expr.span,
        }
    }
}

#[derive(Debug, Serialize)]
pub enum HirUnaryOp {
    Not,
    Negate,
    Deref,
    Ref,
}

#[derive(Debug, Serialize)]
pub enum HirExprKind {
    NumberLiteral(Number),
    StringLiteral(String),
    CharLiteral(char),
    BoolLiteral(bool),

    Local(LocalId),

    Unary {
        op: HirUnaryOp,
        expr: Box<HirExpr>,
    },

    Binary {
        lhs: Box<HirExpr>,
        op: BinOp,
        rhs: Box<HirExpr>,
    },

    Equality {
        lhs: Box<HirExpr>,
        op: EqualityOp,
        rhs: Box<HirExpr>,
    },

    Postfix(HirPostfix),
}

#[derive(Debug, Serialize)]
pub enum HirPostfix {
    Call {
        callee: Box<HirExpr>,
        args: Vec<HirExpr>,
    },

    Index {
        subject: Box<HirExpr>,
        index: Box<HirExpr>,
    },

    MemberAccess {
        subject: Box<HirExpr>,
        target: Box<HirExpr>,
        is_static_access: bool,
    },

    Try {
        against: Box<HirExpr>,
        kind: TryKind,
    },

    Increment(Box<HirExpr>),
    Decrement(Box<HirExpr>),
}

impl HirPostfix {
    pub fn from_ast_postfix(postfix: Postfix, ctx: &mut HirCtx) -> Self {
        match postfix {
            Postfix::FunctionCall { callee, args } => Self::Call {
                callee: Box::new(HirExpr::from_ast_expr(callee, ctx)),
                args: args
                    .into_iter()
                    .map(|arg| HirExpr::from_ast_expr(arg, ctx))
                    .collect(),
            },

            Postfix::Index { subject, index } => Self::Index {
                subject: Box::new(HirExpr::from_ast_expr(subject, ctx)),
                index: Box::new(HirExpr::from_ast_expr(index, ctx)),
            },

            Postfix::MemberAccess {
                subject,
                target,
                is_static_access,
            } => Self::MemberAccess {
                subject: Box::new(HirExpr::from_ast_expr(subject, ctx)),
                target: Box::new(HirExpr::from_ast_expr(target, ctx)),
                is_static_access,
            },

            Postfix::Try(expr, try_kind) => Self::Try {
                against: Box::new(HirExpr::from_ast_expr(expr, ctx)),
                kind: try_kind,
            },

            Postfix::Increment(expr) => {
                Self::Increment(Box::new(HirExpr::from_ast_expr(expr, ctx)))
            }
            Postfix::Decrement(expr) => {
                Self::Decrement(Box::new(HirExpr::from_ast_expr(expr, ctx)))
            }
        }
    }
}
