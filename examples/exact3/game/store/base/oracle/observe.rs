use exact_game_store::Kind;

fn inspect<T>(kind: Kind, rows: usize, owned: bool, saved: bool, id: u64) {
    let width = std::mem::size_of::<T>();
    let alignment = std::mem::align_of::<T>();
    let drops = std::mem::needs_drop::<T>();
    println!(
        "registry,{rows},{width},{alignment},{},{},{},{},{},{},{},{},{},{}",
        id as u32, id >> 32, owned as u32, drops as u32, saved as u32,
        kind.id() as u32, kind.id() >> 32, kind.class() as u32,
        kind.page_bytes(), kind.shape().is_some() as u32,
    );
}

pub fn observe() {
    for rows in [64, 512] {
        for id in [0, 17, 1 << 47, u64::MAX] {
            inspect::<u32>(Kind::saved::<u32>(id, "saved", rows), rows, false, true, id);
            inspect::<u32>(Kind::saved_owned::<u32>(id, "owned", rows), rows, true, true, id);
            inspect::<()>(Kind::derived::<()>(id, "empty", rows), rows, false, false, id);
            inspect::<Vec<u8>>(Kind::derived_owned::<Vec<u8>>(id, "bytes", rows), rows, true, false, id);
        }
    }
}
