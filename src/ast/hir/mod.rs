use crate::ast::{Ast, hir::hir_walker::HIRWalker, visitor::AstWalker};

pub mod hir_walker;
pub mod nodes;

#[derive(Debug)]
pub struct HIR {}

pub fn analyze(ast: &Ast) -> HIR {
    let mut walker = HIRWalker::new();
    walker.visit_ast(ast);

    HIR {}
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Resolvable<I, T> {
    Resolved { id: I, backing: T },
    Unresolved(T),
}
