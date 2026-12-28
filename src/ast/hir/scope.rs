use derive_more::Constructor;
use serde::Serialize;

use crate::ast::hir::{
    IdType,
    symbol::{DefId, LocalId},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Constructor)]
pub struct ScopeId(IdType);

#[derive(Debug, PartialEq, Serialize, Constructor)]
pub struct Scope {
    pub id: ScopeId,
    pub defs: Vec<DefId>,
    pub locals: Vec<LocalId>,
    pub parent: Option<ScopeId>,
}

impl Scope {
    pub fn add_def(&mut self, id: DefId) {
        self.defs.push(id);
    }

    pub fn add_local(&mut self, id: LocalId) {
        self.locals.push(id);
    }
}

#[derive(Debug, Serialize)]
pub struct ScopeRegistery {
    pub scopes: Vec<Scope>,
    pub current_scope: ScopeId,
    pub next_id: IdType,
}

impl ScopeRegistery {
    pub const PROGRAM_SCOPE_ID: IdType = 0;

    pub fn next_id(&mut self) -> ScopeId {
        let id = self.next_id;
        self.next_id += 1;
        ScopeId(id)
    }

    pub fn new() -> Self {
        let program = Scope::new(ScopeId(0), Vec::new(), Vec::new(), None);

        Self {
            scopes: vec![program],
            current_scope: ScopeId(0),
            next_id: 1,
        }
    }
}
