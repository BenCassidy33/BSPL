use derive_more::Constructor;
use miette::{Diagnostic, SourceSpan};
use serde::Serialize;
use thiserror::Error;

use crate::ast::{
    hir::{
        IdType,
        ctx::HirCtx,
        expr::{HirExpr, HirExprKind},
        id::Id,
        symbol::{LocalId, LocalKind, Mutability},
    },
    nodes::{
        ControlStmt, Ident, JumpStmtKind, VarIdentKind, VariableDecleration, expr::Expr, stmt::Stmt,
    },
};

#[derive(Debug, Diagnostic, Error)]
#[error("HirStmtError")]
pub enum HirStmtError {
    #[error("Expected Expression")]
    ExpectedExpression {
        #[label("Expected Expression")]
        span: SourceSpan,
    },

    #[error("Variable Decleration Error: {msg}")]
    VariableDeclerationError { msg: String, span: SourceSpan },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Constructor)]
pub struct HirStmtId(IdType);

impl Id for HirStmtId {
    fn from_usize(value: usize) -> Self {
        Self(value)
    }
}

#[derive(Debug, Serialize)]
pub struct HirStmt {
    id: HirStmtId,
    kind: HirStmtKind,
}

impl HirStmt {
    pub fn from_ast_stmt(ctx: &mut HirCtx, stmt: Stmt) -> miette::Result<Self> {
        let kind = match stmt {
            Stmt::Expr(expr) => HirStmtKind::Expr(HirExpr::from_ast_expr(ctx, expr)?),
            Stmt::Block(block_stmt) => HirStmtKind::Block(
                block_stmt
                    .stmts
                    .into_iter()
                    .map(|stmt| HirStmt::from_ast_stmt(ctx, stmt))
                    .collect::<Result<Vec<_>, _>>()?,
            ),

            Stmt::VariableDecl(var_decl) => HirStmtKind::from_ast_var_decl(ctx, *var_decl)?,
            Stmt::Control(control_stmt) => HirStmtKind::from_control_stmt(ctx, control_stmt)?,
            Stmt::Range(range_stmt) => todo!(),
            Stmt::IfStmt(if_stmt) => todo!(),
            Stmt::MatchStmt(match_stmt) => todo!(),
            Stmt::EnumDecl(enum_decl) => todo!(),
            Stmt::FunctionDecl(function_decl) => todo!(),
            Stmt::StructDecl(struct_decl) => todo!(),
            Stmt::TraitDecl(trait_decl) => todo!(),
            Stmt::WhenStmt(when_stmt) => todo!(),
            Stmt::WhileStmt(while_stmt) => todo!(),
            Stmt::LoopStmt(loop_stmt) => todo!(),
            Stmt::UseStmt(use_stmt) => todo!(),
        };

        Ok(Self {
            id: ctx.stmt_id_gen.next_id(),
            kind,
        })
    }
}

#[derive(Debug, Serialize)]
pub enum HirStmtKind {
    Expr(HirExpr),
    Block(Vec<HirStmt>),

    LoopControl(HirLoopControlStmt),
    Yield(Option<HirExpr>),
    Defer(HirExpr),
    Return(HirExpr),

    VariableDecl(LocalId),
}

#[derive(Debug, Serialize)]
pub enum HirLoopControlStmt {
    Break(Option<HirExpr>),
    Continue(Option<HirExpr>),
}

impl HirStmtKind {
    fn from_control_stmt(ctx: &mut HirCtx, stmt: ControlStmt) -> miette::Result<Self> {
        Ok(match stmt.kind {
            JumpStmtKind::Break => HirStmtKind::LoopControl(HirLoopControlStmt::Break(
                stmt.body
                    .map(|expr| HirExpr::from_ast_expr(ctx, expr))
                    .transpose()?,
            )),

            JumpStmtKind::Continue => HirStmtKind::LoopControl(HirLoopControlStmt::Continue(
                stmt.body
                    .map(|expr| HirExpr::from_ast_expr(ctx, expr))
                    .transpose()?,
            )),

            JumpStmtKind::Yield => HirStmtKind::Yield(
                stmt.body
                    .map(|expr| HirExpr::from_ast_expr(ctx, expr))
                    .transpose()?,
            ),

            JumpStmtKind::Defer => HirStmtKind::Defer(
                stmt.body
                    .map(|expr| HirExpr::from_ast_expr(ctx, expr))
                    .transpose()?
                    .ok_or_else(|| HirStmtError::ExpectedExpression { span: todo!() })?,
            ),

            JumpStmtKind::Return => HirStmtKind::Return(
                stmt.body
                    .map(|expr| HirExpr::from_ast_expr(ctx, expr))
                    .transpose()?
                    .ok_or_else(|| HirStmtError::ExpectedExpression { span: todo!() })?,
            ),
        })
    }

    pub fn from_ast_var_decl(
        ctx: &mut HirCtx,
        var_decl: VariableDecleration,
    ) -> miette::Result<Self> {
        match var_decl.ident {
            VarIdentKind::Destructure(destructure) => todo!(),
            VarIdentKind::Ident(ident) => {
                if var_decl.is_const && var_decl.is_mut {
                    Err(HirStmtError::VariableDeclerationError {
                        msg: String::from(
                            "A variable cannot be both constant and mutable at the same time!",
                        ),
                        span: todo!("Stmts need spans too!"),
                    })?;
                }

                let mutability = if var_decl.is_const {
                    Mutability::Constant
                } else if var_decl.is_static && var_decl.is_mut {
                    Mutability::StaticMut
                } else if var_decl.is_static {
                    Mutability::Static
                } else {
                    Mutability::Mutable
                };

                let initalizer = HirStmt::from_ast_stmt(ctx, var_decl.initalizer)?;

                let id = ctx.create_local(
                    ident,
                    LocalKind::Variable {
                        ty: var_decl.ty.map(|ty| todo!("Handle Types!")),
                        mutability,
                        initalizer,
                    },
                );

                Ok(Self::VariableDecl(id))
            }
        }
    }
}
