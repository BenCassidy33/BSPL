pub mod block_stmt;
pub mod conditional;
pub mod control_stmt;

pub mod fn_decl;
pub mod function_decl;
pub mod generic_decl;
pub mod ty_decl;
pub mod var_decl;

pub mod trait_decl;

pub mod if_stmt;
pub mod match_stmt;

pub mod destructure;
pub mod range;

use crate::ast::{
    Expr, Ident, Token,
    block_stmt::BlockStmt,
    conditional::ConditionalStmt,
    control_stmt::ControlStmt,
    destructure::Destructure,
    function_decl::FunctionDecl,
    generic_decl::{Generic, GenericDecl},
    if_stmt::IfStmt,
    match_stmt::{MatchStmt, MatchStmtArm},
    range::RangeStmt,
    trait_decl::TraitDecl,
    ty_decl::Ty,
    var_decl::VariableDecleration,
};
use chumsky::prelude::*;

#[derive(Debug, Clone)]
pub enum Stmt {
    Expr(Expr),
    VariableDecl(Box<VariableDecleration>),
    Block(BlockStmt),
    Control(ControlStmt),
    FunctionDecl(FunctionDecl),
    Range(RangeStmt),

    IfStmt(IfStmt),
    MatchStmt(MatchStmt),

    Trait(TraitDecl),
}

impl Stmt {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        recursive(|stmt| {
            let expr = Expr::parser().boxed();
            let control = ControlStmt::parser(stmt.clone()).boxed();

            let var_decl = VariableDecleration::parser(stmt.clone()).boxed();
            let fn_decl = FunctionDecl::parser(stmt.clone()).boxed();
            let trait_decl = TraitDecl::parser(stmt.clone()).boxed();

            let if_stmt = IfStmt::parser(stmt.clone()).boxed();
            let match_stmt = MatchStmt::parser(stmt.clone()).boxed();

            let range = RangeStmt::parser().boxed();
            let destructure = Destructure::parser().boxed();

            choice((
                trait_decl.map(Self::Trait),
                fn_decl.map(Self::FunctionDecl),
                var_decl.map(|v| Self::VariableDecl(Box::new(v))),
                match_stmt.map(Self::MatchStmt),
                if_stmt.map(Self::IfStmt),
                range.map(Self::Range),
                control.map(Self::Control),
                expr.map(Self::Expr),
            ))
        })
    }
}
