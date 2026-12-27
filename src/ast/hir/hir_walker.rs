use std::collections::HashMap;

use serde::Serialize;

use crate::ast::{
    hir::{
        HIR, ScopeId,
        symbol::{HIRSymbol, HIRVariable, SymbolId},
        types::TypeKind,
    },
    nodes::{stmt::Stmt, *},
    visitor::AstWalker,
};

#[derive(Debug)]
pub struct HIRWalker<'a> {
    hir: &'a mut HIR,
}

impl<'a> HIRWalker<'a> {
    pub fn new(hir: &'a mut HIR) -> Self {
        Self { hir }
    }
}

impl<'a> AstWalker for HIRWalker<'a> {
    fn visit_variable_decleration(&mut self, node: &VariableDecleration) {
        todo!()
    }

    fn visit_atom(&mut self, node: &Atom) {
        todo!()
    }

    fn visit_unary_op(&mut self, node: &UnaryOp) {
        todo!()
    }

    fn visit_binary_op(&mut self, node: &BinaryOp) {
        todo!()
    }

    fn visit_equality(&mut self, node: &Equality) {
        todo!()
    }

    fn visit_postfix(&mut self, node: &Postfix) {
        todo!()
    }

    fn visit_block_stmt(&mut self, node: &BlockStmt) {
        todo!()
    }

    fn visit_control_stmt(&mut self, node: &ControlStmt) {
        todo!()
    }

    fn visit_range_stmt(&mut self, node: &RangeStmt) {
        todo!()
    }

    fn visit_if_stmt(&mut self, node: &IfStmt) {
        todo!()
    }

    fn visit_match_stmt(&mut self, node: &MatchStmt) {
        todo!()
    }

    fn visit_enum_decl(&mut self, node: &EnumDecl) {
        todo!()
    }

    fn visit_function_decl(&mut self, node: &FunctionDecl) {
        todo!()
    }

    fn visit_struct_decl(&mut self, node: &StructDecl) {
        todo!()
    }

    fn visit_trait_decl(&mut self, node: &TraitDecl) {
        todo!()
    }

    fn visit_when_stmt(&mut self, node: &WhenStmt) {
        todo!()
    }

    fn visit_while_stmt(&mut self, node: &WhileStmt) {
        todo!()
    }

    fn visit_loop_stmt(&mut self, node: &LoopStmt) {
        todo!()
    }

    fn visit_use_stmt(&mut self, node: &UseStmt) {
        todo!()
    }
}
