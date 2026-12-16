use crate::{
    analysis::{
        errors::AnalysisError,
        scope::ScopeManager,
        symbols::SymbolTable,
        ty::{TypeKind, TypeRegistery},
        warnings::AnalysisWarning,
    },
    ast::{AST, Expr, Stmt, stmt},
};

pub mod errors;
pub mod scope;
pub mod symbols;
pub mod ty;
pub mod warnings;

pub struct AnalysisContext {
    pub types: TypeRegistery,
    pub symbols: SymbolTable,
    pub scope_manager: ScopeManager,

    pub errors: Vec<AnalysisError>,
    pub warnings: Vec<AnalysisWarning>,
}

impl AnalysisContext {
    pub fn new() -> Self {
        Self {
            types: TypeRegistery::new(),
            symbols: SymbolTable::new(),
            scope_manager: ScopeManager::new(),

            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }
}

pub fn analyze(tree: &AST) -> AnalysisContext {
    let mut ctx = AnalysisContext::new();
}
