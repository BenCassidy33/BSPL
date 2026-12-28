use derive_more::Constructor;
use serde::Serialize;

use crate::ast::hir::{
    IdType,
    id::{Id, IdGenerator},
    symbol::DefId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Constructor)]
pub struct TypeId(IdType);

impl Id for TypeId {
    fn from_usize(value: usize) -> Self {
        Self(value)
    }
}

#[derive(Debug, Default, Serialize)]
pub struct TypeRegistery {
    id_gen: IdGenerator,
    types: Vec<Type>,
}

impl TypeRegistery {
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Debug, Serialize, Constructor)]
pub struct Type {
    id: TypeId,
    kind: TypeKind,
}

#[derive(Debug, Clone, Serialize)]
pub enum TypeKind {
    Unit,
    Bool,
    Char,
    String,

    Int,
    Uint,
    Float,

    Int8,
    Int16,
    Int32,
    Int64,
    Int128,

    Uint8,
    Uint16,
    Uint32,
    Uint64,
    Uint128,

    Float32,
    Float64,

    Struct { id: DefId },
    Enum { id: DefId },
    Trait { id: DefId },
    Generic { id: DefId, parts: Vec<TypeId> },

    SimpleUnion { parts: Vec<TypeId> },
}
