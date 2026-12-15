use std::collections::HashMap;

use crate::hir::{
    eenum::{Enum, EnumID},
    id::BindingID,
    sstruct::{Struct, StructID},
    types::{PrimitveTypes, TypeId, TypeKind},
};

pub mod eenum;
pub mod id;
pub mod sstruct;
pub mod ttrait;
pub mod types;
pub mod var;

#[derive(Debug, Clone)]
pub struct HIRTypeRegistery {
    pub types: Vec<TypeKind>,
    pub interned: HashMap<TypeKind, TypeId>,
}

impl HIRTypeRegistery {
    pub fn new() -> (Self, PrimitveTypes) {
        let mut s = Self {
            types: Vec::new(),
            interned: HashMap::new(),
        };

        let primitive_types = PrimitveTypes {
            unit: s.insert(TypeKind::Unit),
            bool: s.insert(TypeKind::Bool),
            char: s.insert(TypeKind::Char),

            i8: s.insert(TypeKind::I8),
            i16: s.insert(TypeKind::I16),
            i32: s.insert(TypeKind::I32),
            i64: s.insert(TypeKind::I64),
            i128: s.insert(TypeKind::I128),

            u8: s.insert(TypeKind::U8),
            u16: s.insert(TypeKind::U16),
            u32: s.insert(TypeKind::U32),
            u64: s.insert(TypeKind::U64),
            u128: s.insert(TypeKind::U128),

            f32: s.insert(TypeKind::F32),
            f64: s.insert(TypeKind::F64),

            string: s.insert(TypeKind::String),
        };

        (s, primitive_types)
    }

    pub fn get_id(&mut self, ty: TypeKind) -> Option<TypeId> {
        if let Some(ty_id) = self.interned.get(&ty) {
            return Some(*ty_id);
        }

        if let Some(pos) = self.types.iter().position(|ty_kind| *ty_kind == ty) {
            let ty_id = TypeId(pos as u32);
            self.interned.insert(ty, ty_id.clone());

            return Some(ty_id);
        }

        None
    }

    pub fn insert(&mut self, ty: TypeKind) -> TypeId {
        if self.types.contains(&ty) {
            return TypeId(self.types.iter().position(|ty2| ty == *ty2).unwrap() as u32);
        }

        self.types.push(ty);

        TypeId(self.types.len() as u32)
    }
}

#[derive(Debug, Clone)]
pub struct HIRegistery {
    type_regsitery: HIRTypeRegistery,
    primitive_types: PrimitveTypes,
}

impl HIRegistery {
    pub fn new() -> Self {
        let (reg, primitives) = HIRTypeRegistery::new();

        Self {
            type_regsitery: reg,
            primitive_types: primitives,
        }
    }
}

pub trait HIRNode {
    fn id(&self) -> &BindingID;
}

pub trait IntoHIR {
    fn into(self, hi_registery: &mut HIRegistery) -> impl HIRNode;
}
