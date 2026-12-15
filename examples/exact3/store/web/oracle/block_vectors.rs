pub(super) fn cases() {
    charges();
    use super::case;
    use crate::space::literal;
    for (i, length) in [0, 1, 16, 17, 31, 32, 63, 64, 1008, 1009, 1024, 4096, 4097]
        .into_iter()
        .enumerate()
    {
        case("blocksize", i);
        println!(
            "\treturn sw_chunk_bytes(length: {length}, apple: {})=={}",
            cfg!(target_vendor = "apple"),
            allocated(length)
        );
    }
    let mut random = 91u64;
    let mut next = || {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        (random >> 32) as u8
    };
    for i in 0..10 {
        let mut blocks = Blocks::default();
        let mut trace = vec![];
        for j in 0..85 {
            let file = if j < 24 { 1 } else { 1 + next() % 3 };
            let index = if j < 24 { j } else { next() % 32 };
            let mode = if j < 24 { 0 } else { next() % 7 };
            let key = (file as u32, index as u64 * 4097);
            let mut found = 0;
            match mode {
                0..=2 => blocks.insert(key, &[index]),
                3 | 4 => {
                    let mut byte = [0];
                    let result = blocks.get(key, &mut byte, || Ok(())).unwrap();
                    if result {
                        assert_eq!(byte[0], index);
                        found = 1;
                    }
                }
                5 => blocks.forget(file as u32, key.1..key.1 + 4097 * 5),
                _ => blocks.retire(file as u32),
            }
            let mut edge = |value: Option<&Place>| match value {
                Some((file, offset)) => trace.extend([*file as u8, (*offset / 4097) as u8]),
                None => trace.extend([0, 0]),
            };
            edge(blocks.used.values().next());
            edge(blocks.used.values().next_back());
            trace.extend([mode, file, index, found, blocks.held.len() as u8]);
        }
        case("blockmap", i);
        println!("\treturn sw_test_blocks(trace: {})", literal(&trace));
    }
}

fn charges() {
    use super::case;
    let mut filter = Default::default();
    let (pointer, entry) = crate::run::block_fixture::block(&mut filter);
    let mut cache = Blocks::default();
    let page = vec![0; LONGEST];
    let mut i = 0;
    for at in 0..1100 {
        let place = (2, at);
        let before = cache.charged;
        let old = cache.held.len();
        cache.insert(place, &page);
        if at < 2 || at % 100 == 0 || (i < 20 && old == cache.held.len()) {
            case("blockroom", i);
            i += 1;
            let wanted = if cache.held.len() == old { 3 } else { 4 };
            println!("\treturn sw_block_room(length: {LONGEST}, charge: {}, roots: {ROOTS}, held: {before}, limit: {BLOCK_CACHE}, same: false, layouts: false)=={wanted}",allocated(LONGEST)+ENTRY);
        }
    }
    for (length, at) in [(LONGEST + 1, 1099), (LONGEST, 1099), (1, 1099)] {
        let held = cache.charged;
        let same = cache.held.contains_key(&(2, at));
        cache.insert((2, at), &vec![0; length]);
        let installed = cache
            .held
            .get(&(2, at))
            .is_some_and(|h| h.data.bytes().len() == length);
        case("blockroom", i);
        i += 1;
        println!("\treturn sw_block_room(length: {length}, charge: {}, roots: {ROOTS}, held: {held}, limit: {BLOCK_CACHE}, same: {same}, layouts: false)=={}",allocated(length)+ENTRY,u32::from(installed));
    }
    let mut cache = Blocks::default();
    let mut previous = false;
    for at in 0..22000 {
        let place = (2, at);
        let before = cache.charged;
        let layouts = cache.layouts;
        cache.insert(place, &pointer);
        if layouts > 0 && cache.layouts == 0 {
            case("blockroom", i);
            i += 1;
            println!("\treturn sw_block_room(length: {}, charge: {}, roots: {ROOTS}, held: {before}, limit: {BLOCK_CACHE}, same: false, layouts: true)==2",pointer.len(),allocated(pointer.len())+ENTRY);
        }
        let held = cache.charged;
        cache.checked(place, &entry);
        let present = matches!(cache.held[&place].data, Data::Pointers(_));
        if previous != present || at == 0 {
            case("blockroom", i);
            i += 1;
            println!("\treturn sw_block_upgrade(held: {held}, roots: {ROOTS}, layout: {CHECKED}, full: {}, limit: {BLOCK_CACHE})=={present}",allocated(LONGEST)+ENTRY);
        }
        previous = present;
    }
}
