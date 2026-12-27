use std::collections::HashMap;

use chumsky::span::{SimpleSpan, Span};
use derive_more::Constructor;
use serde::Serialize;

use crate::ast::{
    hir::{
        ScopeId,
        symbol::{HIRSymbol, SymbolId},
    },
    nodes::Ident,
};

#[derive(Debug, PartialEq, Serialize, Constructor)]
pub struct HIRScope {
    pub id: ScopeId,
    pub parent: Option<ScopeId>,
    pub symbols: HashMap<Ident, SymbolId>,
    pub span: SimpleSpan,
}

#[derive(Debug, Serialize)]
pub struct HIRScopeRegistery {
    pub next_scope_id: u32,
    pub program_scope: ScopeId,
    pub current_scope: ScopeId,
    pub registry: HashMap<ScopeId, HIRScope>,
}

impl HIRScopeRegistery {
    pub fn new(program_span: SimpleSpan) -> Self {
        let program_scope_id = ScopeId(0);
        let program_scope = HIRScope::new(program_scope_id, None, HashMap::new(), program_span);

        let mut registry = HashMap::new();
        registry.insert(program_scope_id, program_scope);

        Self {
            next_scope_id: 1,
            program_scope: program_scope_id,
            current_scope: program_scope_id,
            registry,
        }
    }

    pub fn get_scope(&self, scope_id: &ScopeId) -> Option<&HIRScope> {
        self.registry.get(scope_id)
    }

    pub fn get_scope_mut(&mut self, scope_id: &ScopeId) -> Option<&mut HIRScope> {
        self.registry.get_mut(scope_id)
    }

    pub fn get_current_scope(&self) -> &HIRScope {
        self.get_scope(&self.current_scope).unwrap()
    }

    pub fn get_current_scope_mut(&mut self) -> &mut HIRScope {
        let id = self.current_scope;
        self.get_scope_mut(&id).unwrap()
    }

    pub fn insert_into_current_scope(&mut self, symbol: &HIRSymbol) {
        let current_scope = self.get_current_scope_mut();
        let symbol_id = symbol.get_id();
        let symbol_ident = symbol.get_ident();

        current_scope
            .symbols
            .insert(symbol_ident.clone(), *symbol_id);
    }

    pub fn next_scope(&mut self) -> ScopeId {
        let id = self.next_scope_id;
        self.next_scope_id += 1;

        let new_scope = ScopeId(id);
        self.current_scope = new_scope;

        new_scope
    }
}
