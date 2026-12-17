use crate::{
    analysis::{
        AnalysisContext, Resolvable,
        symbols::{Symbol, SymbolId},
        ty::{Type, TypeId, TypeKind},
        visitor::AstVisitor,
    },
    ast::{Expr, Ident, enum_decl::EnumMember, generic_decl::GenericDecl},
};

pub struct TypeDeclerationVisitor<'a> {
    ctx: &'a mut AnalysisContext,
}

impl<'a> TypeDeclerationVisitor<'a> {
    pub fn new(ctx: &'a mut AnalysisContext) -> Self {
        Self { ctx }
    }
}

impl<'a> AstVisitor for TypeDeclerationVisitor<'a> {
    fn visit_enum_decl(&mut self, decl: &crate::ast::enum_decl::EnumDecl) {
        let enum_symbol_id = self.ctx.symbols.next_symbol_id();

        let generics: Vec<(SymbolId, Vec<Resolvable<TypeId>>)> = decl
            .generics
            .as_ref()
            .map(|generic_decl| {
                generic_decl
                    .0
                    .iter()
                    .map(|generic| {
                        let generic_symbol_id = self.ctx.symbols.next_symbol_id();
                        let generic_type_id = self.ctx.types.next_type_id();

                        let ident = generic.0.clone();

                        let backings: Vec<Resolvable<TypeId>> = generic
                            .1
                            .as_ref()
                            .map(|backings| {
                                backings
                                    .iter()
                                    .map(|backing_ident| {
                                        let Some(backing_sym_id) =
                                            self.ctx.symbols.get_symbol_from_ident(backing_ident)
                                        else {
                                            return Resolvable::Unresolved;
                                        };

                                        self.ctx.types.get_type_id_with_symbol_id(backing_sym_id)
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();

                        self.ctx.types.insert_type(Type {
                            id: generic_type_id,
                            kind: TypeKind::Generic {
                                symbol_id: generic_symbol_id,
                                ident,
                                backings: backings.clone(),
                            },
                        });

                        (generic_symbol_id, backings)
                    })
                    .collect()
            })
            .unwrap_or_default();

        let members = decl
            .members
            .iter()
            .map(|member: &EnumMember| {
                let symbol_id = self.ctx.symbols.next_symbol_id();

                let tagged_type = match &member.tagged_type {
                    Some(tt) => {
                        if let Resolvable::Resolved(kind) =
                            self.ctx.types.ty_to_ty_kind(&self.ctx, tt).unwrap()
                        {
                            let type_id = if let Resolvable::Resolved(type_id) =
                                self.ctx.types.get_typeid_of(&kind)
                            {
                                type_id
                            } else {
                                self.ctx.types.next_type_id()
                            };

                            self.ctx.types.insert_type(Type { id: type_id, kind });
                            Some(Resolvable::Resolved(type_id))
                        } else {
                            Some(Resolvable::Unresolved)
                        }
                    }

                    None => None,
                };

                let symbol = Symbol::EnumMember {
                    parent_id: enum_symbol_id,
                    ident: member.ident.clone(),

                    tagged_type,
                };

                self.ctx.symbols.insert_symbol(symbol)
            })
            .collect::<Vec<_>>();
    }

    fn visit_struct_decl(&mut self, decl: &crate::ast::struct_decl::StructDecl) {
        todo!()
    }

    fn visit_trait_decl(&mut self, decl: &crate::ast::trait_decl::TraitDecl) {
        todo!()
    }
}
