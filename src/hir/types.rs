use crate::{
    ast::ty_decl::Ty,
    hir::{IntoHIR, eenum::EnumID, sstruct::StructID, ttrait::TraitID},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TypeId(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TypeKind {
    I8,
    I16,
    I32,
    I64,
    I128,

    U8,
    U16,
    U32,
    U64,
    U128,

    F32,
    F64,

    Unit,
    Bool,
    Char,
    String,

    Primitive(TypeId),

    Pointer {
        mutable: bool,
        inner: TypeId,
    },

    Reference {
        mutable: bool,
        inner: TypeId,
    },

    Array {
        inner: TypeId,
    },

    Struct(StructID),
    Enum(EnumID),
    Trait(TraitID),

    Funtion {
        params: Vec<TypeId>,
        return_type: TypeId,
    },
}

#[derive(Debug, Clone)]
pub struct PrimitveTypes {
    pub unit: TypeId,
    pub bool: TypeId,
    pub char: TypeId,

    pub i8: TypeId,
    pub i16: TypeId,
    pub i32: TypeId,
    pub i64: TypeId,
    pub i128: TypeId,

    pub u8: TypeId,
    pub u16: TypeId,
    pub u32: TypeId,
    pub u64: TypeId,
    pub u128: TypeId,

    pub f32: TypeId,
    pub f64: TypeId,

    pub string: TypeId,
}
