use bspl::ast::{Ast, hir::HIR};

fn main() -> miette::Result<()> {
    // let example = std::fs::read_to_string("./examples/calc.bspl").unwrap();
    let example = r#"
let x = 10;
let y = x + 10;
"#;

    let ast = Ast::parse(example)?;
    let hir = HIR::from(&ast);

    dbg!(hir);

    Ok(())
}
