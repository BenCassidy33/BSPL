use std::collections::HashMap;

use derive_more::Constructor;
use serde::Serialize;

use crate::ast::{
    hir::{ScopeId, symbol::SymbolId},
    nodes::Ident,
};

#[derive(Debug, PartialEq, Serialize, Constructor)]
pub struct HIRScope {
    pub id: ScopeId,
    pub parent: Option<ScopeId>,
    pub symbols: HashMap<Ident, SymbolId>,
}

#[derive(Debug, Serialize)]
pub struct HIRScopeRegistery {
    pub next_scope_id: u32,
    pub program_scope: ScopeId,
    pub current_scope: ScopeId,
    pub registry: HashMap<ScopeId, HIRScope>,
}

impl HIRScopeRegistery {
    pub fn new() -> Self {
        let program_scope_id = ScopeId(0);
        let program_scope = HIRScope::new(program_scope_id, None, HashMap::new());

        let mut registry = HashMap::new();
        registry.insert(program_scope_id, program_scope);

        Self {
            next_scope_id: 1,
            program_scope: program_scope_id,
            current_scope: program_scope_id,
            registry,
        }
    }

    pub fn next_scope(&mut self) -> ScopeId {
        let id = self.next_scope_id;
        self.next_scope_id += 1;

        let new_scope = ScopeId(id);
        self.current_scope = new_scope;

        new_scope
    }
}
