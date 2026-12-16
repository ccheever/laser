fn main() {
    let src = std::path::PathBuf::from(std::env::var_os("RUST_TREE").unwrap());
    let app = std::fs::read_to_string(src.join("tools/browser/app.schema.json"))
        .expect("read tools/browser/app.schema.json")
        .into_bytes();
    let apple = std::fs::read_to_string(src.join("apple/app.schema.json"))
        .expect("read apple/app.schema.json")
        .into_bytes();
    let admission = std::fs::read(src.join("engine/core-plan/tables/admission.in"))
        .expect("read engine/core-plan/tables/admission.in");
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
    let mut header = [0; 4];
    let length = generate(&mut header);
    if length < 0 {
        let size = u32::from_le_bytes(header) as usize;
        assert!(size >= 4, "schema generation exceeds u32");
        let mut message = vec![0; size];
        assert_eq!(generate(&mut message), length);
        panic!("{}", std::str::from_utf8(&message[4..]).unwrap());
    }
    let mut data = vec![0; usize::try_from(length).unwrap()];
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
    println!("pub(crate) const AST_IO_CODES:[&str;6]=[");
    for index in 0..6 {
        let n = ast::ast_io_label(index, &mut key).unwrap();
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
