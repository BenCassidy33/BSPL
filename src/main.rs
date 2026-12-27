use std::path::PathBuf;

use bspl::ast::module::Module;

fn main() -> miette::Result<()> {
    let path = PathBuf::from("./examples/basic.bspl");
    let module = Module::parse(path)?;
    println!("{}", module.into_json());

    Ok(())
}
