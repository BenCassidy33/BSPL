use bspl::{analysis::analyze, ast::AST};

fn main() -> miette::Result<()> {
    // let example = std::fs::read_to_string("./examples/calc.bspl").unwrap();
    let example = "enum test<T: Add> {
        A(T),
        B(int),
        C(string)
    }

    ";

    let tree = AST::parse(&example)?;
    analyze(&tree);

    println!("{:#?}", tree);

    Ok(())
}
