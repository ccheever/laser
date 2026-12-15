fn main() {
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/contract/cli/tests/it/rust_shapes.rs"
    ));
    let src = tests
        .split("r#\"")
        .nth(1)
        .unwrap()
        .split("\"#;")
        .next()
        .unwrap();
    let plan = contract::compile(src).unwrap();
    let binding = contract::rust(&plan, &Default::default()).unwrap();
    for ty in &plan.types {
        let Some((_, body)) = binding.split_once(&format!("pub struct {} {{\n", plan.str(ty.name)))
        else {
            continue;
        };
        for (id, line) in ty.fields.iter().zip(body.lines()) {
            let key = plan.str(plan.fields[id.0 as usize].name);
            let ident = line
                .trim()
                .strip_prefix("pub ")
                .unwrap()
                .split(':')
                .next()
                .unwrap();
            println!("{key}\t{ident}");
        }
    }
}
