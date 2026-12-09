pub mod block_stmt;
pub mod conditional;
pub mod control_stmt;
pub mod if_stmt;
pub mod ty_decl;
pub mod var_decl;

use crate::ast::{
    Expr, Ident, Token, block_stmt::BlockStmt, conditional::ConditionalStmt,
    control_stmt::ControlStmt, ty_decl::Ty, var_decl::VariableDecleration,
};
use chumsky::prelude::*;

#[derive(Debug, Clone)]
pub enum Stmt {
    Expr(Expr),
    VariableDecl(Box<VariableDecleration>),
    Block(BlockStmt),
    Control(ControlStmt),
    Conditional(ConditionalStmt),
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

            choice((
                conditional.map(Self::Conditional),
                var_decl.map(|v| Self::VariableDecl(Box::new(v))),
                control.map(Self::Control),
                expr.map(Self::Expr),
            ))
        })
    }
}
