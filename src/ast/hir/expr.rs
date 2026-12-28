use chumsky::span::SimpleSpan;
use derive_more::Constructor;
use miette::{Diagnostic, SourceSpan};
use serde::Serialize;
use thiserror::Error;

use crate::{
    ast::{
        hir::{
            IdType,
            ctx::HirCtx,
            diagnostics::LoweringError,
            id::Id,
            symbol::{Local, LocalId},
        },
        nodes::{
            Atom, BinOp, BinaryOp, EqualityOp, Postfix, UnaryOp,
            expr::{self, Expr, ExprKind, TryKind},
        },
    },
    number::Number,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Constructor)]
pub struct HirExprId(IdType);

impl Id for HirExprId {
    fn from_usize(value: usize) -> Self {
        Self(value)
    }
}

#[derive(Debug, Serialize)]
pub struct HirExpr {
    pub id: HirExprId,
    pub kind: HirExprKind,
    pub span: SimpleSpan,
}

#[derive(Debug, Clone, Error, Diagnostic)]
#[error("HirExprError")]
pub enum HirExprError {
    #[error("unresolved identifier `{identifier}`")]
    #[diagnostic(code(bspl::hir::unresolved_identifier))]
    UnresolvedIdentifier {
        identifier: String,

        #[label("this identifier has not yet been declared")]
        span: SourceSpan,
    },

    #[error("invalid expression")]
    InvalidExpression,
}

impl HirExpr {
    pub fn from_ast_expr(ctx: &mut HirCtx, expr: Expr) -> miette::Result<Self> {
        let span = expr.span;
        let kind = match expr.kind {
            ExprKind::Atom(atom) => match atom {
                Atom::NumberLiteral(number) => HirExprKind::NumberLiteral(number),
                Atom::StringLiteral(s) => HirExprKind::StringLiteral(s),
                Atom::CharLiteral(c) => HirExprKind::CharLiteral(c),
                Atom::Grouped(expr) => return HirExpr::from_ast_expr(ctx, *expr),
                Atom::Identifier(ident) => {
                    let id = ctx.resolve_local(&ident).ok_or_else(|| {
                        HirExprError::UnresolvedIdentifier {
                            identifier: ident.to_string(),
                            span: SourceSpan::new(span.start.into(), span.end - span.start),
                        }
                    })?;

                    HirExprKind::Local(id)
                }
            },

            ExprKind::UnaryOp(unary_op) => match *unary_op {
                UnaryOp::Not(expr) => HirExprKind::Unary {
                    op: HirUnaryOp::Not,
                    expr: Box::new(HirExpr::from_ast_expr(ctx, expr)?),
                },

                UnaryOp::Negate(expr) => HirExprKind::Unary {
                    op: HirUnaryOp::Negate,
                    expr: Box::new(HirExpr::from_ast_expr(ctx, expr)?),
                },

                UnaryOp::Deref(expr) => HirExprKind::Unary {
                    op: HirUnaryOp::Deref,
                    expr: Box::new(HirExpr::from_ast_expr(ctx, expr)?),
                },

                UnaryOp::Ref(expr) => HirExprKind::Unary {
                    op: HirUnaryOp::Ref,
                    expr: Box::new(HirExpr::from_ast_expr(ctx, expr)?),
                },
            },

            ExprKind::BinaryOp(binary_op) => HirExprKind::Binary {
                lhs: Box::new(HirExpr::from_ast_expr(ctx, binary_op.left)?),
                op: binary_op.op,
                rhs: Box::new(HirExpr::from_ast_expr(ctx, binary_op.right)?),
            },

            ExprKind::Equality(equality) => HirExprKind::Equality {
                lhs: Box::new(HirExpr::from_ast_expr(ctx, equality.left)?),
                op: equality.op,
                rhs: Box::new(HirExpr::from_ast_expr(ctx, equality.right)?),
            },

            ExprKind::Postfix(postfix) => {
                HirExprKind::Postfix(HirPostfix::from_ast_postfix(*postfix, ctx)?)
            }
        };

        Ok(Self {
            id: ctx.expr_id_gen.next_id(),
            kind,
            span,
        })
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
    pub fn from_ast_postfix(postfix: Postfix, ctx: &mut HirCtx) -> miette::Result<Self> {
        match postfix {
            Postfix::FunctionCall { callee, args } => Ok(Self::Call {
                callee: Box::new(HirExpr::from_ast_expr(ctx, callee)?),
                args: args
                    .into_iter()
                    .map(|arg| HirExpr::from_ast_expr(ctx, arg))
                    .collect::<Result<Vec<_>, _>>()?,
            }),

            Postfix::Index { subject, index } => Ok(Self::Index {
                subject: Box::new(HirExpr::from_ast_expr(ctx, subject)?),
                index: Box::new(HirExpr::from_ast_expr(ctx, index)?),
            }),

            Postfix::MemberAccess {
                subject,
                target,
                is_static_access,
            } => Ok(Self::MemberAccess {
                subject: Box::new(HirExpr::from_ast_expr(ctx, subject)?),
                target: Box::new(HirExpr::from_ast_expr(ctx, target)?),
                is_static_access,
            }),

            Postfix::Try(expr, try_kind) => Ok(Self::Try {
                against: Box::new(HirExpr::from_ast_expr(ctx, expr)?),
                kind: try_kind,
            }),

            Postfix::Increment(expr) => Ok(Self::Increment(Box::new(HirExpr::from_ast_expr(
                ctx, expr,
            )?))),

            Postfix::Decrement(expr) => Ok(Self::Decrement(Box::new(HirExpr::from_ast_expr(
                ctx, expr,
            )?))),
        }
    }
}
