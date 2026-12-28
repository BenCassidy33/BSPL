use serde::Serialize;

use crate::ast::hir::symbol::HirSymbolTable;

pub mod decl;
pub mod expr;
pub mod lowering;
pub mod scope;
pub mod stmt;
pub mod symbol;
pub mod types;

type IdType = u32;

#[derive(Debug, Serialize)]
pub struct HirCtx {
    symbols: HirSymbolTable,
}

impl HirCtx {
    pub fn new() -> Self {
        Self {
            symbols: HirSymbolTable::default(),
        }
    }
}
