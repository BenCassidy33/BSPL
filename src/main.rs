use bspl::ast::AST;

fn main() -> miette::Result<()> {
    // let example = std::fs::read_to_string("./examples/calc.bspl").unwrap();
    let example = "enum test<T: Add> {
        A((T, string)),
    }
    ";

    let tree = AST::parse(&example)?;

    println!("{:#?}", tree);
    Ok(())
}
