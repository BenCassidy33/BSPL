pub mod type_decleration_visitor;

use crate::{
    analysis::{
        errors::AnalysisError,
        scope::ScopeManager,
        symbols::SymbolTable,
        ty::{TypeKind, TypeRegistery},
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

pub trait AstVisitor {
    fn visit_ast(&mut self, ast: &AST) {
        walk_ast(self, ast);
    }

    fn visit_block(&mut self, block: &BlockStmt) {
        walk_block(self, block);
    }

    fn visit_stmt(&mut self, stmt: &Stmt) {
        walk_stmt(self, stmt);
    }

    fn visit_expr(&mut self, expr: &Expr) {}

    fn visit_function_decl(&mut self, function: &FunctionDecl) {}
    fn visit_struct_decl(&mut self, decl: &StructDecl) {}
    fn visit_enum_decl(&mut self, decl: &EnumDecl) {}
    fn visit_trait_decl(&mut self, decl: &TraitDecl) {}
    fn visit_variable_decl(&mut self, decl: &Box<VariableDecleration>) {}

    fn visit_if_stmt(&mut self, stmt: &IfStmt) {}
    fn visit_match_stmt(&mut self, stmt: &MatchStmt) {}
    fn visit_when_stmt(&mut self, stmt: &WhenStmt) {}
    fn visit_while_stmt(&mut self, stmt: &WhileStmt) {}
    fn visit_loop_stmt(&mut self, stmt: &LoopStmt) {}
    fn visit_use_stmt(&mut self, stmt: &UseStmt) {}

    fn visit_range_stmt(&mut self, stmt: &RangeStmt) {}
}

fn walk_ast<V: AstVisitor + ?Sized>(visitor: &mut V, ast: &AST) {
    for stmt in ast.stmts.iter() {
        visitor.visit_stmt(stmt);
    }
}

fn walk_block<V: AstVisitor + ?Sized>(visitor: &mut V, block: &BlockStmt) {
    for stmt in block.stmts.iter() {
        walk_stmt(visitor, stmt);
    }
}

fn walk_stmt<V: AstVisitor + ?Sized>(visitor: &mut V, stmt: &Stmt) {
    match stmt {
        Stmt::Expr(expr) => visitor.visit_expr(expr),
        Stmt::Block(block_stmt) => visitor.visit_block(block_stmt),

        Stmt::Range(range_stmt) => visitor.visit_range_stmt(&range_stmt),

        Stmt::IfStmt(if_stmt) => visitor.visit_if_stmt(&if_stmt),
        Stmt::WhenStmt(when_stmt) => visitor.visit_when_stmt(&when_stmt),
        Stmt::WhileStmt(while_stmt) => visitor.visit_while_stmt(&while_stmt),
        Stmt::LoopStmt(loop_stmt) => visitor.visit_loop_stmt(&loop_stmt),
        Stmt::MatchStmt(match_stmt) => visitor.visit_match_stmt(&match_stmt),
        Stmt::VariableDecl(variable_decleration) => {
            visitor.visit_variable_decl(variable_decleration)
        }

        Stmt::EnumDecl(enum_decl) => visitor.visit_enum_decl(enum_decl),
        Stmt::FunctionDecl(function_decl) => visitor.visit_function_decl(function_decl),
        Stmt::StructDecl(struct_decl) => visitor.visit_struct_decl(struct_decl),
        Stmt::TraitDecl(trait_decl) => visitor.visit_trait_decl(trait_decl),

        Stmt::UseStmt(use_stmt) => visitor.visit_use_stmt(&use_stmt),

        // this will get removed later
        Stmt::Control(control_stmt) => unreachable!(),
    }
}
