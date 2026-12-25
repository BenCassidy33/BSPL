use std::collections::HashMap;

use derive_more::Constructor;
use serde::Serialize;

use crate::ast::{
    hir::{ScopeId, types::TypeId},
    nodes::{Ident, IdentOrPath, VariableDecleration},
};

#[derive(Debug, PartialEq, Serialize)]
pub enum HIRSymbol {
    Variable(HIRVariable),
    Function(HIRFunction),
    Struct(HIRStruct),
    Enum(HIREnum),
    Trait(HIRTrait),
    Generic(HIRGeneric),
}

#[derive(Debug, PartialEq, Serialize, Constructor)]
pub struct HIRVariable {
    pub id: SymbolId,
    pub ident: Ident,
    pub scope: ScopeId,
}

#[derive(Debug, PartialEq, Serialize, Constructor)]
pub struct HIRFunction {
    pub id: SymbolId,
    pub ident: IdentOrPath,
    pub scope: ScopeId,
}

#[derive(Debug, PartialEq, Serialize, Constructor)]
pub struct HIRStruct {
    pub id: SymbolId,
    pub struct_scope: ScopeId,
    pub ident: Ident,
    pub generics: Vec<SymbolId>,
    pub fields: Vec<SymbolId>,
}

#[derive(Debug, PartialEq, Serialize, Constructor)]
pub struct HIRStructField {
    pub id: SymbolId,
    pub scope: ScopeId,
    pub ident: Ident,
    pub ty: TypeId,
}

#[derive(Debug, PartialEq, Serialize, Constructor)]
pub struct HIREnum {
    pub id: SymbolId,
    pub scope: ScopeId,
    pub generics: Vec<SymbolId>,
    pub ident: Ident,
    pub variants: Vec<SymbolId>,
}

#[derive(Debug, PartialEq, Serialize, Constructor)]
pub struct HIREnumVariant {
    pub id: SymbolId,
    pub scope: ScopeId,
    pub ident: Ident,
    pub tagged_ty: Option<TypeId>,
}

#[derive(Debug, PartialEq, Serialize, Constructor)]
pub struct HIRTrait {
    pub id: SymbolId,
    pub ident: Ident,
    pub members: Vec<SymbolId>,
}

#[derive(Debug, PartialEq, Serialize, Constructor)]
pub struct HIRGeneric {
    pub id: SymbolId,
    pub ident: Ident,
    pub bounds: Vec<TypeId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct SymbolId(pub u32);

#[derive(Debug, Default, Serialize)]
pub struct HIRSymbolTable {
    next_symbol_id: u32,
    table: HashMap<SymbolId, HIRSymbol>,
}

impl HIRSymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next_symbol_id(&mut self) -> SymbolId {
        let id = self.next_symbol_id;
        self.next_symbol_id += 1;
        SymbolId(id)
    }
}
