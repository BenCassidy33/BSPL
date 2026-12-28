use std::path::PathBuf;

use bspl::ast::{
    Ast,
    hir::{ctx::HirCtx, expr::HirExpr, stmt::HirStmt},
    nodes::stmt::Stmt,
};

fn main() -> miette::Result<()> {
    let path = vec![PathBuf::from("./examples/basic.bspl")];
    let ast = Ast::parse(path)?;
    let stmt = ast.modules[0].stmts[0].clone();

    let mut ctx = HirCtx::new();
    let hir = HirStmt::from_ast_stmt(&mut ctx, stmt)?;
    println!("{:#?}", hir);

    Ok(())
}
