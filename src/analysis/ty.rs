use std::collections::HashMap;

use chumsky::primitive;

use crate::{
    analysis::{
        AnalysisContext,
        symbols::{SymbolId, SymbolTable},
    },
    ast::{
        token::Token,
        ty_decl::{Ty, TyIdent},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Mutability {
    #[default]
    Const,
    Mut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TypeId(u32);

impl TypeId {
    pub fn id(&self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Hash)]
pub enum TypeKind {
    Unit,
    Bool,
    Char,
    String,

    Int {
        bits: u32,
    },

    Uint {
        bits: u32,
    },

    Float {
        bits: u32,
    },

    Pointer {
        ty_id: TypeId,
        mutability: Mutability,
    },

    Reference {
        ty_id: TypeId,
        mutability: Mutability,
    },

    Array(TypeId),

    Struct {
        symbol_id: SymbolId,
        generics: Vec<TypeId>,
    },

    Enum {
        symbol_id: SymbolId,
        generics: Vec<TypeId>,
    },

    Trait {
        symbol_id: SymbolId,
        generics: Vec<TypeId>,
        functions: Vec<TypeId>,
    },

    Generic {
        symbol_id: SymbolId,
        backings: Vec<TypeId>,
    },

    Function {
        symbol_id: SymbolId,
        params: Vec<TypeId>,
        variadics: Vec<TypeId>,
        generics: Vec<TypeId>,
        return_ty: TypeId,
        is_async: bool,
    },

    SimpleUnion(Vec<TypeId>),

    // any number type returned from an expression
    OpaqueNumerical,

    // 'int'
    OpaqueInt,

    // 'uint'
    OpaqueUint,

    // 'float'
    OpaqueFloat,

    OpaqueSelf,
}

#[derive(Debug)]
pub struct TypeRegistery {
    next_type_id: u32,
    types: HashMap<TypeId, TypeKind>,
}

impl TypeRegistery {
    pub const PRIMITIVE_TYPES: [TypeKind; 19] = [
        TypeKind::Unit,
        TypeKind::Bool,
        TypeKind::Char,
        TypeKind::String,
        TypeKind::OpaqueInt,   // "int"
        TypeKind::OpaqueUint,  // "uint"
        TypeKind::OpaqueFloat, // "float"
        TypeKind::Int { bits: 8 },
        TypeKind::Int { bits: 16 },
        TypeKind::Int { bits: 32 },
        TypeKind::Int { bits: 64 },
        TypeKind::Int { bits: 128 },
        TypeKind::Uint { bits: 8 },
        TypeKind::Uint { bits: 16 },
        TypeKind::Uint { bits: 32 },
        TypeKind::Uint { bits: 64 },
        TypeKind::Uint { bits: 128 },
        TypeKind::Float { bits: 32 },
        TypeKind::Float { bits: 64 },
    ];

    pub fn new() -> Self {
        let mut s = Self {
            next_type_id: 0,
            types: HashMap::new(),
        };

        s.init_primitive_types();

        s
    }

    pub fn init_primitive_types(&mut self) {
        for primitive in Self::PRIMITIVE_TYPES {
            let ty_id = self.insert_ty_kind(primitive);

            self.insert_ty_kind(TypeKind::Pointer {
                ty_id,
                mutability: Mutability::Const,
            });

            self.insert_ty_kind(TypeKind::Pointer {
                ty_id,
                mutability: Mutability::Mut,
            });

            self.insert_ty_kind(TypeKind::Reference {
                ty_id,
                mutability: Mutability::Const,
            });

            self.insert_ty_kind(TypeKind::Reference {
                ty_id,
                mutability: Mutability::Mut,
            });
        }
    }

    pub fn next_type_id(&mut self) -> TypeId {
        let id = self.next_type_id;
        self.next_type_id += 1;

        TypeId(id)
    }

    pub fn get_typeid_of(&self, ty: &TypeKind) -> Option<TypeId> {
        for (ty_id, ty_kind) in &self.types {
            if ty_kind == ty {
                return Some(*ty_id);
            }
        }

        None
    }

    pub fn insert_ty_kind(&mut self, ty_kind: TypeKind) -> TypeId {
        if let Some(id) = self.get_typeid_of(&ty_kind) {
            return id;
        }

        let id = self.next_type_id();
        self.types.insert(id, ty_kind);

        id
    }

    pub fn ty_to_ty_kind(&mut self, ctx: &AnalysisContext, ty: Ty) -> anyhow::Result<TypeKind> {
        match ty {
            Ty::Ty {
                ty_ident,
                generic_bounds,
            } => match ty_ident {
                TyIdent::Builtin(token) => {
                    if generic_bounds.is_some() {
                        return Err(anyhow::anyhow!(
                            "Primitive types do not have generic paramaters."
                        ));
                    }

                    let ty_kind = match token {
                        Token::Unit => TypeKind::Unit,
                        Token::Bool => TypeKind::Bool,
                        Token::Char => TypeKind::Char,
                        Token::String => TypeKind::String,
                        Token::Int => TypeKind::OpaqueInt,
                        Token::Uint => TypeKind::OpaqueUint,
                        Token::Float => TypeKind::OpaqueFloat,
                        Token::Int8 => TypeKind::Int { bits: 8 },
                        Token::Int16 => TypeKind::Int { bits: 16 },
                        Token::Int32 => TypeKind::Int { bits: 32 },
                        Token::Int64 => TypeKind::Int { bits: 64 },
                        Token::Int128 => TypeKind::Int { bits: 128 },
                        Token::UInt8 => TypeKind::Uint { bits: 8 },
                        Token::UInt16 => TypeKind::Uint { bits: 16 },
                        Token::UInt32 => TypeKind::Uint { bits: 32 },
                        Token::UInt64 => TypeKind::Uint { bits: 64 },
                        Token::UInt128 => TypeKind::Uint { bits: 128 },
                        Token::Float32 => TypeKind::Float { bits: 32 },
                        Token::Float64 => TypeKind::Float { bits: 64 },

                        _ => return Err(anyhow::anyhow!("Not a valid type.")),
                    };

                    Ok(ty_kind)
                }

                TyIdent::Ident(ident) => {
                    // ctx.types.get_typeid_of(symbol);
                    todo!();
                }

                TyIdent::SelfTy => Ok(TypeKind::OpaqueSelf),
            },

            Ty::Ref { ty, mutability } => todo!(),
            Ty::Ptr { ty, mutability } => todo!(),
            Ty::Array { ty, size } => todo!(),

            Ty::SimpleUnion(items) => todo!(),
            Ty::Callback(callback_ty) => todo!(),
        }
    }
}
