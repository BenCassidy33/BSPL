#[derive(Debug, Clone, Copy, PartialEq, Hash)]
pub struct SymbolId(u32);

pub struct Symbol {
    id: SymbolId,
}

pub struct SymbolTable {}
