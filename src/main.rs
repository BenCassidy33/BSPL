use std::path::PathBuf;

use bspl::ast::Ast;

fn main() -> miette::Result<()> {
    let path = vec![PathBuf::from("./examples/basic.bspl")];
    let ast = Ast::parse(path)?;
    println!("{}", ast.into_json());

    Ok(())
}
