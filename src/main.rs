use bspl::ast::AST;

fn main() -> miette::Result<()> {
    // let example = std::fs::read_to_string("./examples/calc.bspl").unwrap();

    let example = r#"
trait Shape {
    fn area(&self): u32
    fn perimiter(): u32
}

struct Square {
    width: u32
    height: u32

    fn area(&self): u32 {
        return self.width * self.height
    }
}

"#;

    let tree = AST::parse(example)?;
    println!("{:#?}", tree);

    Ok(())
}
