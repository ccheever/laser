fn main() {
    let src = std::path::PathBuf::from(std::env::var_os("RUST_TREE").unwrap());
    let app = std::fs::read(src.join("tools/browser/app.schema.json")).unwrap();
    let apple = std::fs::read(src.join("apple/app.schema.json")).unwrap();
    let admission = std::fs::read(src.join("engine/core-plan/tables/admission.in")).unwrap();
    let cap = app.len().max(apple.len());
    let generate = |dst: &mut [u8]| {
        ast::ast_generate(
            &app,
            &apple,
            &admission,
            &mut vec![0; app.len()],
            &mut vec![0; apple.len()],
            &mut vec![0; cap],
            &mut vec![0; cap],
            dst,
        )
        .unwrap()
    };
    let mut data = vec![0; usize::try_from(generate(&mut [])).unwrap()];
    assert_eq!(generate(&mut data), data.len() as i64);
    if std::env::args().len() > 1 {
        std::fs::write(std::env::args_os().nth(1).unwrap(), &data).unwrap();
    }
    print!("{}", std::str::from_utf8(&data).unwrap());
    let mut key = [0; 256];
    println!("pub(crate) const AST_LABELS:[&str;9]=[");
    for i in 0..9 {
        let n = ast::ast_label(i, &mut key).unwrap();
        println!("{:?},", std::str::from_utf8(&key[..n as usize]).unwrap());
    }
    println!("];");
    println!("const IMPACT_NAMES:[&str;6]=[");
    for tag in 1..=6 {
        let n = ast::ast_impact_encode(tag, &mut key).unwrap() as usize;
        println!("{},", std::str::from_utf8(&key[..n]).unwrap());
    }
    println!("];");
}
