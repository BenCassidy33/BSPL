use std::collections::HashMap;

use crate::{
    analysis::{Resolvable, ty::TypeId},
    ast::Ident,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SymbolId(u32);

impl SymbolId {
    pub fn id(&self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariableSymbol {
    id: SymbolId,
    ident: Ident,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GenericSymbol {
    id: SymbolId,
    ident: Ident,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Symbol {
    Variable(VariableSymbol),
    GenericSymbol(GenericSymbol),

    Enum {
        symbol_id: SymbolId,
        generics: Vec<SymbolId>,
        members: Vec<SymbolId>,
    },

    EnumMember {
        parent_id: SymbolId,
        ident: Ident,
        tagged_type: Option<Resolvable<TypeId>>,
    },
}

#[derive(Debug, Default)]
pub struct SymbolTable {
    next_symbol_id: u32,
    symbols: HashMap<SymbolId, Symbol>,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next_symbol_id(&mut self) -> SymbolId {
        let id = self.next_symbol_id;
        self.next_symbol_id += 1;
        SymbolId(id)
    }

    pub fn get_symbol(&self, symbol_id: &SymbolId) -> Option<&Symbol> {
        self.symbols.get(symbol_id)
    }

    pub fn get_symbol_id_of(&self, symbol: &Symbol) -> Option<SymbolId> {
        for (id, sym) in &self.symbols {
            if sym == symbol {
                return Some(*id);
            }
        }

        None
    }

    pub fn get_symbol_from_ident(&self, ident: &Ident) -> Option<SymbolId> {
        for (id, sym) in &self.symbols {
            match sym {
                Symbol::Variable(variable_symbol) if variable_symbol.ident == *ident => {
                    return Some(*id);
                }

                Symbol::GenericSymbol(generic_symbol) if generic_symbol.ident == *ident => {
                    return Some(*id);
                }

                _ => continue,
            }
        }

        None
    }

    pub fn insert_symbol(&mut self, symbol: Symbol) -> SymbolId {
        // if let Some(id) = self.get_symbol_id_of(&symbol) {
        //     return id;
        // }

        let id = self.next_symbol_id();
        self.symbols.insert(id, symbol);
        id
    }
}
