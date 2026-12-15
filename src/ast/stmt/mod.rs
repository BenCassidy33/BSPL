pub mod block_stmt;
pub mod conditional;
pub mod control_stmt;

pub mod enum_decl;
pub mod function_decl;
pub mod generic_decl;
pub mod ty_decl;
pub mod var_decl;

pub mod struct_decl;
pub mod trait_decl;

pub mod if_stmt;
pub mod match_stmt;
pub mod when_stmt;

pub mod loops;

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
    loops::{LoopStmt, WhileStmt},
    match_stmt::{MatchStmt, MatchStmtArm},
    range::RangeStmt,
    struct_decl::StructDecl,
    trait_decl::TraitDecl,
    ty_decl::Ty,
    var_decl::VariableDecleration,
    when_stmt::WhenStmt,
};
use chumsky::prelude::*;
use serde::Serialize;

#[derive(Debug, Default, Clone, Serialize)]
pub enum Visibility {
    #[default]
    Private,
    Public,
}

impl Visibility {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        select! {
            Token::Priv => Visibility::Private,
            Token::Pub => Visibility::Public
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub enum Stmt {
    Expr(Expr),
    Block(BlockStmt),
    Control(ControlStmt),
    Range(RangeStmt),

    IfStmt(IfStmt),
    MatchStmt(MatchStmt),

    VariableDecl(Box<VariableDecleration>),
    FunctionDecl(FunctionDecl),
    StructDecl(StructDecl),
    TraitDecl(TraitDecl),

    WhenStmt(WhenStmt),
    WhileStmt(WhileStmt),
    LoopStmt(LoopStmt),
}

impl Stmt {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        recursive(|stmt| {
            let expr = Expr::parser().boxed();
            let control = ControlStmt::parser(stmt.clone()).boxed();

            let var_decl = VariableDecleration::parser(stmt.clone()).boxed();
            let fn_decl = FunctionDecl::parser(stmt.clone()).boxed();
            let trait_decl = TraitDecl::parser(stmt.clone()).boxed();
            let struct_decl = StructDecl::parser(stmt.clone()).boxed();

            let while_stmt = WhileStmt::parser(stmt.clone()).boxed();
            let loop_stmt = LoopStmt::parser(stmt.clone()).boxed();
            let when_stmt = WhenStmt::parser(stmt.clone()).boxed();

            let if_stmt = IfStmt::parser(stmt.clone()).boxed();
            let match_stmt = MatchStmt::parser(stmt.clone()).boxed();

            let range = RangeStmt::parser().boxed();
            let destructure = Destructure::parser().boxed();

            choice((
                struct_decl.map(Self::StructDecl),
                while_stmt.map(Self::WhileStmt),
                when_stmt.map(Self::WhenStmt),
                loop_stmt.map(Self::LoopStmt),
                trait_decl.map(Self::TraitDecl),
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
