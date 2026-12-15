pub(super) fn cases() {
    charges();
    block_meter();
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

fn block_meter() {
    use super::case;
    use crate::space::literal;
    let apple = cfg!(target_vendor = "apple");
    let mut filter = Default::default();
    let (pointer, entry) = crate::run::block_fixture::block(&mut filter);
    let at = (7, entry.offset + 42);
    let run = crate::run::block_fixture::run();
    let length = pointer.len();
    let end = entry.offset + length as u64;
    let cost = allocated(length) + ENTRY;
    let start = || {
        println!("\tvar costs: FixedArray[u64,3]=fixed_new()\n\tvar meter: FixedArray[u64,6]=fixed_new()");
        println!("\tif not sw_block_costs(entry: {}, age: {}, word: {}, layout: {}, apple: {apple}, edit costs: costs.as_mut_slice()): return false",size_of::<(Place,Held)>(),size_of::<(u64,Place)>(),size_of::<usize>(),size_of::<Checked>());
        println!(
            "\tif costs[0]!={ROOTS} or costs[1]!={ENTRY} or costs[2]!={CHECKED}: return false"
        );
    };
    let event = |code: u32, charge: usize, checked: bool| {
        println!("\tif not sw_block_event(edit meter: meter.as_mut_slice(), costs: costs.as_slice(), event: {code}, charge: {charge}, checked: {checked}): return false");
    };
    let check = |blocks: &Blocks| {
        for (i, n) in [
            blocks.charged as u64,
            blocks.layouts as u64,
            blocks.tick,
            blocks.peak as u64,
            blocks.changes[0],
            blocks.changes[1],
        ]
        .into_iter()
        .enumerate()
        {
            println!("\tif meter[{i}]!={n}: return false");
        }
    };
    for (i, limit) in [
        0,
        ROOTS + cost + CHECKED + allocated(LONGEST) + ENTRY,
        ROOTS + cost,
        ROOTS + cost * 2,
    ]
    .into_iter()
    .enumerate()
    {
        let mut blocks = Blocks {
            limit,
            ..Default::default()
        };
        case("blockmeter", i);
        start();
        println!(
            "\tif sw_block_limit(override_bytes: {limit})!={}: return false",
            blocks.limit()
        );
        blocks.insert(at, &pointer);
        event(1, cost, false);
        check(&blocks);
        let mut got = vec![0; length];
        for n in [length - 1, length] {
            let hit = blocks.get(at, &mut got[..n], || Ok(())).unwrap();
            println!("\tif sw_block_read(have: {length}, want: {n}, exists: true, need_layout: false, layout: false)!={hit}: return false");
            if hit {
                event(0, 0, false);
            }
            check(&blocks);
        }
        println!("\tvar copy: FixedArray[u8,{length}]=fixed_new()");
        println!("\tif not sw_block_copy(bytes: {}, edit dst: copy.as_mut_slice()) or sa_compare(a: copy.as_slice(), b: {})!=0: return false",literal(&pointer),literal(&got));
        for n in [end - 1, end] {
            let result = blocks.with_pointers((7, 42, n), &run, &entry, None, || Ok(()), |_, _| {});
            println!(
                "\tif sw_block_extent(offset: {}, span: {length}, length: {n})!={}: return false",
                entry.offset,
                result.is_ok()
            );
            if let Ok(yes) = result {
                println!("\tif sw_block_read(have: {length}, want: {length}, exists: true, need_layout: true, layout: false)!={yes}: return false");
            }
        }
        blocks.checked(at, &entry);
        let checked = blocks.layouts != 0;
        if checked {
            event(2, 0, false);
        }
        check(&blocks);
        let charged = blocks.held[&at].data.charge();
        println!("\tif sw_block_cost(length: {length}, costs: costs.as_slice(), checked: {checked}, apple: {apple})!={charged}: return false");
        blocks.retire(at.0);
        event(4, charged, checked);
        check(&blocks);
        println!("\treturn true");
    }
    let mut blocks = Blocks {
        limit: ROOTS + cost + CHECKED + allocated(LONGEST) + ENTRY,
        ..Default::default()
    };
    case("blockmeter", 4);
    start();
    blocks.insert(at, &pointer);
    event(1, cost, false);
    blocks.checked(at, &entry);
    event(2, 0, false);
    let full = allocated(LONGEST) + ENTRY;
    for file in 10..13 {
        let old = blocks.held.len();
        let layouts = blocks.layouts;
        let evicted = blocks.changes[1];
        blocks.insert((file, 10), &vec![42; LONGEST]);
        if layouts > 0 && blocks.layouts == 0 {
            event(3, 0, false);
        }
        for n in evicted..blocks.changes[1] {
            event(5, if n == 0 { cost } else { full }, false);
        }
        assert_eq!(
            blocks.held.len() + ((blocks.changes[1] - evicted) as usize),
            old + 1
        );
        event(1, full, false);
        check(&blocks);
    }
    println!("\treturn true");
    for i in 0..5 {
        case("blocklisted", i);
        let mut cache = Blocks::default();
        for j in 0..12 {
            cache.insert((j % 5, j as u64), &[1]);
        }
        cache.forget(0, 0..10);
        let want = cache.retired(|f| f <= i as u32);
        println!("\tvar nodes: FixedArray[u64,60]=fixed_new()\n\tvar state: FixedArray[u32,3]=fixed_new()");
        for (n, (file, _)) in cache.held.keys().enumerate() {
            println!("\tnodes[{}]={}", 5 * n, file + 1);
        }
        println!("\tvar listed=false\n\tfor j in 0..<13:\n\t\tif not sw_block_unlisted(nodes: nodes.as_slice(), edit state: state.as_mut_slice(), listed:): return state[2]=={want}\n\t\tlisted=state[1]<={i}\n\treturn false");
    }
}
