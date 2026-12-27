use std::collections::HashMap;

use chumsky::span::SimpleSpan;
use derive_more::Constructor;
use either::Either;
use serde::Serialize;

use crate::ast::{hir::symbol::SymbolId, nodes::IdentOrPath};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct TypeId(pub u32);

#[derive(Debug, PartialEq, Serialize, Constructor)]
pub struct HIRType {
    pub id: TypeId,
    pub name: IdentOrPath,
    pub kind: TypeKind,
    pub span: SimpleSpan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum TypeKind {
    Unit,
    Bool,
    Char,
    String,

    Int8,
    Int16,
    Int32,
    Int64,
    Int128,

    UInt8,
    UInt16,
    UInt32,
    UInt64,
    UInt128,

    Generic { id: SymbolId, bounds: Vec<TypeId> },
    Callback { args: Vec<TypeId>, ret: TypeId },

    Struct(SymbolId),
    Enum(SymbolId),
    Trait(SymbolId),
    SimpleUnion(SymbolId),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct StructField {
    id: SymbolId,
    ty: TypeId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct EnumField {
    id: SymbolId,
    tagged_ty: Option<TypeId>,
}

#[derive(Debug, Default, Serialize)]
pub struct HIRTypeRegistery {
    next_type_id: u32,
    registery: HashMap<TypeId, HIRType>,
}

impl HIRTypeRegistery {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next_type_id(&mut self) -> TypeId {
        let id = self.next_type_id;
        self.next_type_id += 1;
        TypeId(id)
    }

    pub fn get_type_id_of(&self, ty: TypeKind) -> TypeId {
        todo!()
    }
}
