use std::path::PathBuf;

use bspl::ast::{
    Ast,
    hir::{HirCtx, expr::HirExpr},
    nodes::stmt::Stmt,
};

fn main() -> miette::Result<()> {
    let path = vec![PathBuf::from("./examples/basic.bspl")];
    let ast = Ast::parse(path)?;
    let Stmt::Expr(expr) = ast.modules[0].stmts[0].clone() else {
        todo!()
    };

    let mut ctx = HirCtx::new();
    let hir = HirExpr::from_ast_expr(expr, &mut ctx);
    println!("{:#?}", hir);

    Ok(())
}
