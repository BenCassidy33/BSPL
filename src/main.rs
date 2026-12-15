use bspl::ast::AST;

fn main() -> miette::Result<()> {
    let example = std::fs::read_to_string("./examples/calc.bspl").unwrap();

    let tree = AST::parse(&example)?;
    println!("{:#?}", tree);

    Ok(())
}
