use std::collections::HashMap;

use chumsky::span::SimpleSpan;
use derive_more::Constructor;
use serde::Serialize;

use crate::ast::{
    hir::{ScopeId, types::TypeId},
    nodes::{Ident, IdentOrPath, VariableDecleration},
};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HIRSymbol {
    pub id: SymbolId,
    pub kind: HIRSymbolKind,
    pub span: SimpleSpan,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum HIRSymbolKind {
    Variable(HIRVariable),
    Function(HIRFunction),
    Struct(HIRStruct),
    Enum(HIREnum),
    Trait(HIRTrait),
    Generic(HIRGeneric),
}

impl HIRSymbol {
    pub fn get_id(&self) -> &SymbolId {
        &self.id
    }

    pub fn get_ident(&self) -> &Ident {
        match &self.kind {
            HIRSymbolKind::Variable(hirvariable) => &hirvariable.ident,
            HIRSymbolKind::Function(hirfunction) => match &hirfunction.ident {
                IdentOrPath::Ident(ident) => ident,
                IdentOrPath::Path(path) => path.parts.last().expect("Empty Identifier!"),
            },
            HIRSymbolKind::Struct(hirstruct) => &hirstruct.ident,
            HIRSymbolKind::Enum(hirenum) => &hirenum.ident,
            HIRSymbolKind::Trait(hirtrait) => &hirtrait.ident,
            HIRSymbolKind::Generic(hirgeneric) => &hirgeneric.ident,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Constructor)]
pub struct HIRVariable {
    pub type_id: Option<TypeId>,
    pub ident: Ident,
    pub scope: ScopeId,
    pub span: SimpleSpan,
}

#[derive(Debug, Clone, PartialEq, Serialize, Constructor)]
pub struct HIRFunction {
    pub ident: IdentOrPath,
    pub scope: ScopeId,
    pub args: Vec<SymbolId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Constructor)]
pub struct HIRFunctionArg {
    pub ident: Ident,
    pub type_id: Option<TypeId>,
    pub span: SimpleSpan,
}

#[derive(Debug, Clone, PartialEq, Serialize, Constructor)]
pub struct HIRStruct {
    pub struct_scope: ScopeId,
    pub ident: Ident,
    pub generics: Vec<SymbolId>,
    pub fields: Vec<SymbolId>,
    pub span: SimpleSpan,
}

#[derive(Debug, Clone, PartialEq, Serialize, Constructor)]
pub struct HIRStructField {
    pub scope: ScopeId,
    pub ident: Ident,
    pub ty: TypeId,
    pub span: SimpleSpan,
}

#[derive(Debug, Clone, PartialEq, Serialize, Constructor)]
pub struct HIREnum {
    pub scope: ScopeId,
    pub generics: Vec<SymbolId>,
    pub ident: Ident,
    pub variants: Vec<SymbolId>,
    pub span: SimpleSpan,
}

#[derive(Debug, Clone, PartialEq, Serialize, Constructor)]
pub struct HIREnumVariant {
    pub scope: ScopeId,
    pub ident: Ident,
    pub tagged_ty: Option<TypeId>,
    pub span: SimpleSpan,
}

#[derive(Debug, Clone, PartialEq, Serialize, Constructor)]
pub struct HIRTrait {
    pub ident: Ident,
    pub members: Vec<SymbolId>,
    pub span: SimpleSpan,
}

#[derive(Debug, Clone, PartialEq, Serialize, Constructor)]
pub struct HIRGeneric {
    pub ident: Ident,
    pub bounds: Vec<TypeId>,
    pub span: SimpleSpan,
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

    pub fn insert_symbol(&mut self, symbol: HIRSymbol) {
        self.table.insert(*symbol.get_id(), symbol);
    }
}
