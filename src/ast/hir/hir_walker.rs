use std::collections::HashMap;

use crate::ast::{hir::nodes::HIRType, nodes::*, visitor::AstWalker};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Id(pub u32);

#[derive(Debug, PartialEq, Hash)]
pub struct HIRSymbol {
    id: Id,
    ident: IdentOrPath,
}

#[derive(Debug, PartialEq, Hash)]
pub struct HIRScope {}

#[derive(Debug, Default)]
pub struct HIRWalker {
    next_symbol_id: u32,
    next_scope_id: u32,

    variables: HashMap<Id, HIRSymbol>,
    types: HashMap<Id, HIRType>,
    scopes: HashMap<Id, HIRScope>,
}

impl HIRWalker {
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    fn next_id(id: &mut u32) -> Id {
        let i = *id;
        *id += 1;
        Id(i)
    }

    pub fn next_symbol_id(&mut self) -> Id {
        Self::next_id(&mut self.next_symbol_id)
    }

    pub fn next_scope_id(&mut self) -> Id {
        Self::next_id(&mut self.next_scope_id)
    }
}

impl AstWalker for HIRWalker {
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
