use std::collections::HashMap;

use serde::Serialize;

use crate::ast::{
    Ast,
    hir::{
        hir_walker::HIRWalker,
        scopes::{HIRScope, HIRScopeRegistery},
        symbol::{HIRSymbol, HIRSymbolTable},
        types::{HIRType, HIRTypeRegistery},
    },
    visitor::AstWalker,
};

pub mod hir_walker;
pub mod scopes;
pub mod symbol;
pub mod types;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub enum Mutability {
    #[default]
    Const,
    Static,
    Mut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct ScopeId(pub u32);

#[derive(Debug)]
pub struct HIR {
    types: HIRTypeRegistery,
    symbols: HIRSymbolTable,
    scopes: HIRScopeRegistery,
}

impl HIR {
    pub fn new() -> Self {
        Self {
            types: HIRTypeRegistery::new(),
            symbols: HIRSymbolTable::new(),
            scopes: HIRScopeRegistery::new(),
        }
    }
}

pub fn analyze(ast: &Ast) -> HIR {
    let mut hir = HIR::new();
    let mut walker = HIRWalker::new(&mut hir);

    walker.visit_ast(ast);

    hir
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Resolvable<I, T> {
    Resolved { id: I, backing: T },
    Unresolved(T),
}
