use std::collections::HashMap;

use crate::analysis::symbols::SymbolId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScopeId(u32);

impl ScopeId {
    pub fn id(&self) -> u32 {
        self.0
    }
}

#[derive(Debug)]
pub struct Scope {
    pub id: ScopeId,
    pub captured_symbols: Vec<SymbolId>,
}

impl Scope {
    pub fn new(id: ScopeId) -> Self {
        Self {
            id,
            captured_symbols: Vec::new(),
        }
    }
}

#[derive(Debug, Default)]
pub struct ScopeManager {
    next_scope_id: u32,
    scopes: HashMap<ScopeId, Scope>,
}

impl ScopeManager {
    pub fn new() -> Self {
        Self::default()
    }
}
