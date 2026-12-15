include!(concat!(env!("ASH_ABI"), "/shell.rs"));
fn main() {
    let data: Vec<u8> = (0..)
        .map(|i| ash_boundary_byte(i).unwrap())
        .take_while(|&b| b != 256)
        .map(|b| b as u8)
        .collect();
    let fields: Vec<_> = std::str::from_utf8(&data)
        .unwrap()
        .split_terminator('\0')
        .collect();
    assert_eq!(fields.len() % 4, 0);
    println!("pub const BOUNDARY_ENTRIES:&[BoundaryEntry]=&[");
    for row in fields.chunks_exact(4) {
        println!(
            "BoundaryEntry{{name:{:?},signature:{:?},parameters:{:?},units:{:?}}},",
            row[0], row[1], row[2], row[3]
        );
    }
    println!(
        "];\npub const BOUNDARY_FINGERPRINT:u64={};",
        ash_fingerprint().unwrap()
    );
    let text = |class| {
        let bytes: Vec<_> = (0..)
            .map(|i| ash_route_byte(class, i).unwrap())
            .take_while(|&v| v != 256)
            .map(|v| v as u8)
            .collect();
        String::from_utf8(bytes).unwrap()
    };
    let routes = text(false);
    let entries: Vec<_> = routes.split_terminator('\0').collect();
    assert_eq!(entries.len() * 4, fields.len());
    println!("#[cfg(any(test,target_os=\"android\"))]\nmacro_rules! boundary {{ ($entries:ident) => {{ $entries! {{");
    for (row, route) in fields.chunks_exact(4).zip(entries) {
        println!(
            "{}, {:?}, {:?}, {:?}, {};",
            row[0], row[1], row[2], row[3], route
        );
    }
    println!("}} }}; }}\n#[cfg(target_os=\"android\")] pub(crate) use boundary;");
    println!(
        "{}",
        include_str!("register.rs").replace("ASH_CLASS", &text(true))
    );
}
