use std::ops::{Index, IndexMut};

use derive_more::Constructor;
use serde::Serialize;

use crate::ast::hir::{
    IdType,
    id::{Id, IdGenerator},
    symbol::{DefId, LocalId},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Constructor)]
pub struct ScopeId(IdType);

impl Id for ScopeId {
    fn from_usize(value: usize) -> Self {
        Self(value)
    }
}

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
    pub id_gen: IdGenerator,
}

impl Index<ScopeId> for ScopeRegistery {
    type Output = Scope;

    fn index(&self, index: ScopeId) -> &Self::Output {
        &self.scopes[index.0]
    }
}

impl IndexMut<ScopeId> for ScopeRegistery {
    fn index_mut(&mut self, index: ScopeId) -> &mut Self::Output {
        &mut self.scopes[index.0]
    }
}

impl ScopeRegistery {
    pub const PROGRAM_SCOPE_ID: IdType = 0;

    pub fn next_id(&mut self) -> ScopeId {
        self.id_gen.next_id()
    }

    pub fn new() -> Self {
        let program = Scope::new(ScopeId(0), Vec::new(), Vec::new(), None);

        Self {
            scopes: vec![program],
            current_scope: ScopeId(0),
            id_gen: IdGenerator::new(1),
        }
    }

    pub fn push_local(&mut self, id: LocalId, scope: ScopeId) {
        self[scope].locals.push(id);
    }

    pub fn push_local_current(&mut self, id: LocalId) {
        self.push_local(id, self.current_scope);
    }
}
