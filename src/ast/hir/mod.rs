use crate::ast::hir::expr::HirExpr;

pub mod ctx;
pub mod decl;
pub mod expr;
pub mod id;
pub mod lowering;
pub mod scope;
pub mod stmt;
pub mod symbol;
pub mod types;

pub mod diagnostics;

type IdType = usize;
