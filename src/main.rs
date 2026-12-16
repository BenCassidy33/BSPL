use bspl::{analysis::analyze, ast::AST};

fn main() -> miette::Result<()> {
    // let example = std::fs::read_to_string("./examples/calc.bspl").unwrap();
    let example = "let x: int = 5";

    let tree = AST::parse(&example)?;
    analyze(&tree);

    println!("{:#?}", tree);

    Ok(())
}
