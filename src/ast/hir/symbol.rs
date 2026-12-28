use std::ops::{Deref, DerefMut, Index, IndexMut};

use derive_more::Constructor;
use serde::Serialize;

use crate::ast::{hir::IdType, nodes::Ident};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Constructor)]
pub struct DefId(IdType);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Constructor)]
pub struct LocalId(IdType);

#[derive(Debug, Serialize)]
pub struct HirDef {
    pub id: DefId,
    pub kind: HirDefKind,

    pub ident: String,
    pub connonical_path: String,
}

#[derive(Debug, Serialize)]
pub enum HirDefKind {
    Struct,
    Trait,
    Function,
}

#[derive(Debug, Serialize)]
pub struct HirLocal {
    pub id: LocalId,
    pub ident: Ident,
}

#[derive(Debug, Default, Serialize, Constructor)]
pub struct LocalTable {
    pub table: Vec<HirLocal>,
}

impl LocalTable {
    pub fn next_id(&mut self) -> LocalId {
        LocalId(self.table.len() as IdType)
    }
}

impl Deref for LocalTable {
    type Target = Vec<HirLocal>;

    fn deref(&self) -> &Self::Target {
        &self.table
    }
}

impl DerefMut for LocalTable {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.table
    }
}

#[derive(Debug, Default, Serialize, Constructor)]
pub struct DefTable {
    pub table: Vec<HirDef>,
}

impl DefTable {
    pub fn next_id(&mut self) -> DefId {
        DefId(self.table.len() as IdType)
    }
}

impl Deref for DefTable {
    type Target = Vec<HirDef>;

    fn deref(&self) -> &Self::Target {
        &self.table
    }
}

impl DerefMut for DefTable {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.table
    }
}

#[derive(Debug, Default, Serialize, Constructor)]
pub struct HirSymbolTable {
    pub defs: DefTable,
    pub locals: LocalTable,
}

impl Index<DefId> for HirSymbolTable {
    type Output = HirDef;

    fn index(&self, index: DefId) -> &Self::Output {
        &self.defs.table[index.0 as usize]
    }
}

impl IndexMut<DefId> for HirSymbolTable {
    fn index_mut(&mut self, index: DefId) -> &mut Self::Output {
        &mut self.defs.table[index.0 as usize]
    }
}

impl Index<LocalId> for HirSymbolTable {
    type Output = HirLocal;

    fn index(&self, index: LocalId) -> &Self::Output {
        &self.locals.table[index.0 as usize]
    }
}

impl IndexMut<LocalId> for HirSymbolTable {
    fn index_mut(&mut self, index: LocalId) -> &mut Self::Output {
        &mut self.locals.table[index.0 as usize]
    }
}

impl HirSymbolTable {
    pub fn next_def_id(&mut self) -> DefId {
        self.defs.next_id()
    }

    pub fn next_local_id(&mut self) -> LocalId {
        self.locals.next_id()
    }

    pub fn push_local(&mut self, local: HirLocal) {
        self.locals.push(local);
    }

    pub fn push_def(&mut self, def: HirDef) {
        self.defs.push(def);
    }
}
