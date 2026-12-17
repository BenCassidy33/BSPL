use std::{fmt::Debug, hash::Hash};

use crate::{
    analysis::{
        errors::AnalysisError,
        scope::ScopeManager,
        symbols::SymbolTable,
        ty::{TypeKind, TypeRegistery},
        visitor::{AstVisitor, type_decleration_visitor::TypeDeclerationVisitor},
        warnings::AnalysisWarning,
    },
    ast::{
        AST, Expr, Stmt,
        block_stmt::BlockStmt,
        enum_decl::EnumDecl,
        function_decl::FunctionDecl,
        if_stmt::IfStmt,
        loops::{LoopStmt, WhileStmt},
        match_stmt::MatchStmt,
        range::RangeStmt,
        stmt,
        struct_decl::StructDecl,
        trait_decl::TraitDecl,
        use_stmt::UseStmt,
        var_decl::VariableDecleration,
        when_stmt::WhenStmt,
    },
};

pub mod errors;
pub mod scope;
pub mod symbols;
pub mod ty;
pub mod visitor;
pub mod warnings;

pub enum Resolvable<R> {
    Resolved(R),
    Unresolved,
}

impl<T> Resolvable<T> {
    pub fn is_resolved(&self) -> bool {
        matches!(self, Resolvable::Resolved(_))
    }

    pub fn get_resolved(self) -> Option<T> {
        match self {
            Self::Resolved(inner) => Some(inner),
            Self::Unresolved => None,
        }
    }
}

impl<T: Debug> Debug for Resolvable<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Resolved(arg0) => f.debug_tuple("Resolved").field(arg0).finish(),
            Self::Unresolved => write!(f, "Unresolved"),
        }
    }
}

impl<T: Clone> Clone for Resolvable<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Resolved(arg0) => Self::Resolved(arg0.clone()),
            Self::Unresolved => Self::Unresolved,
        }
    }
}

impl<T: PartialEq> PartialEq for Resolvable<T> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Resolved(l0), Self::Resolved(r0)) => l0 == r0,
            _ => core::mem::discriminant(self) == core::mem::discriminant(other),
        }
    }
}

impl<T: Hash> Hash for Resolvable<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);
    }
}

#[derive(Debug)]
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

pub fn analyze(ast: &AST) {
    let mut ctx = AnalysisContext::new();

    let mut decl_visitor = TypeDeclerationVisitor::new(&mut ctx);

    decl_visitor.visit_ast(ast);

    dbg!(ctx);
}
