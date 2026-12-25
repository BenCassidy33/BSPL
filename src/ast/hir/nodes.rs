use crate::ast::{
    hir::{
        Resolvable,
        hir_walker::{HIRWalker, Id},
    },
    nodes::{Ident, Ty},
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mutability {
    Mut,
    #[default]
    Const,
    Static,
}

pub struct HIRGeneric {}

#[derive(Debug, Clone, PartialEq)]
pub enum HIRType {
    Unit,
    Char,
    Bool,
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

    Ref { ref_mutibility: Mutability },
    Ptr { ptr_mutibility: Mutability },

    SimpleUnion { items: Vec<Resolvable<Id, Ty>> },

    Struct(Id),
    Enum(Id),

    Callback { args: Vec<Id>, ret: Id },
}

impl HIRType {
    fn from_ty(ty: Ty, walker: HIRWalker) -> Self {
        match ty {
            Ty::SimpleUnion(items) => todo!(),

            Ty::Ty {
                ty_ident,
                generic_bounds,
            } => todo!(),

            Ty::Ref { ty, mutability } => todo!(),
            Ty::Ptr { ty, mutability } => todo!(),
            Ty::Array { ty, size } => todo!(),
            Ty::TupleTy { parts } => todo!(),

            Ty::Callback(callback_ty) => todo!(),
        }
    }
}

pub struct HIRVarDecl {
    id: Id,
    ident: Ident,
}
