use std::collections::HashMap;

use crate::ast::Ident;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SymbolId(u32);

impl SymbolId {
    pub fn id(&self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Symbol {
    symbol_id: SymbolId,
    ident: Ident,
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

    pub fn get_symbol_id_of(&self, symbol: &Symbol) -> Option<SymbolId> {
        for (id, sym) in &self.symbols {
            if sym == symbol {
                return Some(*id);
            }
        }

        None
    }

    pub fn insert_symbol_from_ident(&mut self, ident: Ident) -> SymbolId {
        let symbol_id = self.next_symbol_id();
        self.symbols.insert(symbol_id, Symbol { symbol_id, ident });

        symbol_id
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
