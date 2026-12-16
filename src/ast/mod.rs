pub mod expr;
pub mod stmt;
pub mod token;

pub use expr::*;
pub use stmt::*;

use chumsky::prelude::*;
use logos::Logos;
use serde::Serialize;

use crate::{
    ast::{
        block_stmt::BlockStmt,
        enum_decl::EnumDecl,
        function_decl::FunctionDecl,
        if_stmt::IfStmt,
        loops::{LoopStmt, WhileStmt},
        match_stmt::MatchStmt,
        range::RangeStmt,
        struct_decl::StructDecl,
        token::Token,
        trait_decl::TraitDecl,
        var_decl::VariableDecleration,
        when_stmt::WhenStmt,
    },
    errors::SyntaxError,
};

#[derive(Debug, Clone, Serialize)]
pub struct AST {
    pub stmts: Vec<Stmt>,
}

impl AST {
    pub fn parse(src: &str) -> miette::Result<Self> {
        let lexer = Token::lexer(src);

        let mut tokens = Vec::new();
        let mut spans = Vec::new();

        for (token, span) in lexer.spanned() {
            if let Ok(token) = token {
                if token == Token::LineComment {
                    continue;
                }

                tokens.push(token);
                spans.push(span);
            }
        }

        Self::parser()
            .parse(tokens.as_slice())
            .into_result()
            .map_err(|errors| {
                let error = errors.into_iter().next().unwrap();
                SyntaxError::new(src, &spans, error)
            })
            .map_err(Into::into)
    }

    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        Stmt::parser()
            .repeated()
            .collect::<Vec<_>>()
            .map(|stmts| Self { stmts })
    }
}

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

    fn visit_expr(&mut self, expr: &Expr);

    fn visit_function_decl(&mut self, function: &FunctionDecl);
    fn visit_struct_decl(&mut self, decl: &StructDecl);
    fn visit_enum_decl(&mut self, decl: &EnumDecl);
    fn visit_trait_decl(&mut self, decl: &TraitDecl);
    fn visit_variable_decl(&mut self, decl: &Box<VariableDecleration>);

    fn visit_if_stmt(&mut self, stmt: &IfStmt);
    fn visit_match_stmt(&mut self, stmt: &MatchStmt);
    fn visit_when_stmt(&mut self, stmt: &WhenStmt);
    fn visit_while_stmt(&mut self, stmt: &WhileStmt);
    fn visit_loop_stmt(&mut self, stmt: &LoopStmt);

    fn visit_range_stmt(&mut self, stmt: &RangeStmt);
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

        Stmt::UseStmt(use_stmt) => todo!(),

        // this will get removed later
        Stmt::Control(control_stmt) => unreachable!(),
    }
}
