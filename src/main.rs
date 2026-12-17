use bspl::ast::Ast;

fn main() -> miette::Result<()> {
    // let example = std::fs::read_to_string("./examples/calc.bspl").unwrap();
    let example = "enum test<T: std::ops::Add> {
        A((T, string)),
    }

    async fn test::run_test(&self) {
        // ...
    }
    ";

    let tree = Ast::parse(&example)?;

    println!("{:#?}", tree);
    Ok(())
}
