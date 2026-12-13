pub mod block_stmt;
pub mod conditional;
pub mod control_stmt;
pub mod fn_decl;
pub mod function_decl;
pub mod generic_decl;
pub mod if_stmt;
pub mod ty_decl;
pub mod var_decl;

use crate::ast::{
    Expr, Ident, Token,
    block_stmt::BlockStmt,
    conditional::ConditionalStmt,
    control_stmt::ControlStmt,
    function_decl::FunctionDecl,
    generic_decl::{Generic, GenericDecl},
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
    Conditional(ConditionalStmt),
    Generic(GenericDecl),
    FunctionDecl(FunctionDecl),
}

impl Stmt {
    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        recursive(|stmt| {
            let expr = Expr::parser().boxed();
            let ty = Ty::parser(stmt.clone()).boxed();
            let block = BlockStmt::parser(stmt.clone()).boxed();
            let control = ControlStmt::parser(stmt.clone()).boxed();
            let var_decl = VariableDecleration::parser(stmt.clone()).boxed();
            let conditional = ConditionalStmt::parser(stmt.clone()).boxed();
            let fn_decl = FunctionDecl::parser(stmt.clone()).boxed();

            choice((
                fn_decl.map(Self::FunctionDecl),
                conditional.map(Self::Conditional),
                var_decl.map(|v| Self::VariableDecl(Box::new(v))),
                control.map(Self::Control),
                expr.map(Self::Expr),
            ))
        })
    }
}
