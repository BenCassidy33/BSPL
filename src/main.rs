use bspl::ast::AST;

fn main() -> miette::Result<()> {
    // let example = std::fs::read_to_string("./examples/calc.bspl").unwrap();

    let example = r#"
pub async fn area(&self): u32 {
    return self.width * self.height
}

"#;

    let tree = AST::parse(example)?;
    println!("{:#?}", tree);

    Ok(())
}
