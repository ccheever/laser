pub fn harvest() {
    record_loaded();
    let content = exact_game_core::authoring::describe::<Content<0x35>, ()>().unwrap();
    let normal = exact_game_core::authoring::describe::<Ordinary, ()>().unwrap();
    let supplied = content
        .columns
        .iter()
        .find(|c| c.name == "content-test.Blob")
        .unwrap();
    let regular = normal.columns.iter().find(|c| c.id == supplied.id).unwrap();
    println!(
        "resource_sorts {} {} {}",
        supplied.id, supplied.sort as u32, regular.sort as u32
    );
    for n in [1, 8, 16, 1024, 4096] {
        for entry in [start::<Content<0x35>>(n), start::<Content<0x53>>(n)] {
            let v = entry.world().resource::<Blob>();
            let digest = Sim::inspect(&entry.save()).unwrap().content[0].1;
            println!(
                "maker {n} {} {digest} {}",
                v.bytes[0],
                entry.content_work().hashed
            );
        }
    }
}
