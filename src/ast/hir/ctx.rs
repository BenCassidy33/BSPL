use serde::Serialize;

use crate::ast::{
    hir::{
        diagnostics::Diagnostics,
        id::IdGenerator,
        scope::ScopeRegistery,
        symbol::{Local, LocalId, LocalKind, SymbolTable},
    },
    nodes::Ident,
};

#[derive(Debug, Serialize)]
pub struct HirCtx {
    pub symbols: SymbolTable,
    pub scopes: ScopeRegistery,

    #[serde(skip)]
    pub expr_id_gen: IdGenerator,

    #[serde(skip)]
    pub stmt_id_gen: IdGenerator,

    #[serde(skip)]
    pub diagnostics: Diagnostics,
}

impl HirCtx {
    pub fn new() -> Self {
        Self {
            symbols: SymbolTable::default(),
            scopes: ScopeRegistery::new(),

            expr_id_gen: IdGenerator::default(),
            stmt_id_gen: IdGenerator::default(),

            diagnostics: Diagnostics::new(),
        }
    }

    pub fn create_local(&mut self, ident: Ident, kind: LocalKind) -> LocalId {
        let id = self.symbols.next_local_id();
        let local = Local {
            id,
            ident,
            kind,
            scope: self.scopes.current_scope,
        };

        self.symbols.push_local(local);
        self.scopes.push_local_current(id);

        id
    }

    pub fn resolve_local(&self, ident: &Ident) -> Option<LocalId> {
        self.symbols
            .locals
            .iter()
            .find(|local| &local.ident == ident)
            .map(|local| local.id)
    }
}
