fn lease_vectors() {
    use crate::{LeasePolicy, Leases};
    for (i, path) in ["", "a/store", "./store", "/a/../b"]
        .into_iter()
        .enumerate()
    {
        let leases = Leases::default();
        let dir = Path::new(path);
        let mut guards = vec![];
        case("lease", i);
        println!("\tvar s: FixedArray[u64,4]=fixed_new()");
        for (command, generation, epoch) in [
            (0, 0, 0),
            (0, 0, 0),
            (1, 0, 0),
            (2, 0, 0),
            (2, 0, 0),
            (1, 0, 0),
            (1, 0, 0),
            (0, 0, 0),
            (3, 3, 7),
            (3, 2, 11),
            (3, 3, 6),
            (3, 3, 9),
            (3, 5, 4),
            (2, 0, 0),
            (0, 0, 0),
            (2, 0, 0),
        ] {
            match command {
                0 | 1 => {
                    let exclusive = command == 1;
                    let result = leases.claim(dir, exclusive);
                    println!("\tif sw_claim(edit state: s.as_mut_slice(), exclusive: {exclusive})!={}: return false",result.is_ok());
                    if let Ok(guard) = result {
                        guards.push(guard);
                    }
                }
                2 => {
                    drop(guards.pop().unwrap());
                    let erase = !path.is_empty() && !leases.0.borrow().named.contains_key(dir);
                    println!("\tif sw_release(edit state: s.as_mut_slice(), named: {})!={}: return false",!path.is_empty(),u32::from(erase));
                }
                3 => {
                    leases.record(dir, generation, epoch);
                    println!("\tif not sw_record(edit state: s.as_mut_slice(), generation: {generation}, epoch: {epoch}): return false");
                }
                _ => unreachable!(),
            }
            let registry = leases.0.borrow();
            let lease = if path.is_empty() {
                Some(&registry.unnamed)
            } else {
                registry.named.get(dir)
            };
            if let Some(l) = lease {
                println!(
                    "\tif s[0]!={} or s[1]!={} or s[2]!={} or s[3]!={}: return false",
                    l.handles,
                    u32::from(l.exclusive),
                    l.published.0,
                    l.published.1
                );
            }
        }
        println!("\treturn true");
    }
    let names = ["alpha", "beta", "delta", "omega"];
    for (i, name) in [
        "aardvark", "alpha", "beta", "charlie", "delta", "epsilon", "omega", "x",
    ]
    .into_iter()
    .enumerate()
    {
        let leases = Leases::default();
        let guards: Vec<_> = names
            .iter()
            .map(|n| leases.claim(Path::new(n), true).unwrap())
            .collect();
        let registry = leases.0.borrow();
        let dir = Path::new(name);
        let pos = registry
            .named
            .keys()
            .take_while(|p| p.as_path() < dir)
            .count();
        let found = registry.named.contains_key(dir);
        let orders: Vec<_> = registry
            .named
            .keys()
            .map(|p| (p.as_path().cmp(dir) as i32 + 1) as u8)
            .collect();
        case("path", i);
        println!(
            "\treturn sw_test_path(trace: {}, index: {pos}, found: {found})",
            literal(&orders)
        );
        drop(registry);
        drop(guards);
    }
    for (i, (g, e, pg, pe)) in [
        (0, 0, 0, 0),
        (0, 0, 1, 1),
        (3, 4, 3, 8),
        (3, 8, 3, 8),
        (2, 8, 3, 7),
        (4, 2, 3, 9),
        (1, u64::MAX, 0, 2),
    ]
    .into_iter()
    .enumerate()
    {
        case("fence", i);
        let fence = crate::fence(e, pe).is_ok();
        println!("\tif sw_fence(requested: {e}, recorded: {pe})!={fence}: return false");
        println!("\treturn sw_open_fence(generation: {g}, epoch: {e}, published: {pg}, recorded: {pe})=={}",g>pg||fence);
    }
    for (i, (generation, first, log)) in [
        (0, 0, None),
        (10, 22, Some(3)),
        (u64::MAX, 0, Some(8)),
        (u64::MAX - 1, u64::MAX, Some(88)),
    ]
    .into_iter()
    .enumerate()
    {
        let files = Fixture::new();
        let store = crate::WebDirectory::new(files)
            .open(Path::new(""), 1)
            .unwrap();
        let mut state = store.state;
        state.generation = generation;
        state.first = first;
        let result = crate::advance(state, 7, log);
        case("advance", i);
        println!("\tvar s: FixedArray[u64,4]=fixed_new()\n\ts[0]={generation}\n\ts[3]={first}");
        println!(
            "\tif sw_advance(edit fields: s.as_mut_slice(), epoch: 7, log: {})!={}: return false",
            log.unwrap_or(0),
            result.is_ok()
        );
        let a = result.unwrap_or(state);
        if generation == u64::MAX {
            println!("\treturn s[0]=={generation} and s[3]=={first}");
        } else {
            println!(
                "\treturn s[0]=={} and s[1]=={} and s[2]=={} and s[3]=={}",
                a.generation,
                a.epoch,
                a.log.unwrap_or(0),
                a.first
            );
        }
    }
    for (i, present) in [
        vec![],
        vec![0],
        vec![2, 1, 0, 6, 6, 4, 2, 5],
        vec![u32::MAX],
        vec![u32::MAX - 1, 15, 0],
        vec![1, 2, 8, 12, 17, 0, 7],
    ]
    .into_iter()
    .enumerate()
    {
        for (j, next) in [0, 1, 7, 19, u32::MAX].into_iter().enumerate() {
            let live = [2, 4, 8];
            let n = crate::next_number(&present, next).map_or(1 << 32, u64::from);
            let r = crate::requests(&present, &live, next);
            case("requests", i * 5 + j);
            println!("\tvar p: FixedArray[u32,8]=fixed_new()\n\tvar l: FixedArray[u32,3]=fixed_new()\n\tvar f: FixedArray[u32,8]=fixed_new()");
            for (k, v) in present.iter().enumerate() {
                println!("\tp[{k}]={v}");
            }
            for (k, v) in live.iter().enumerate() {
                println!("\tl[{k}]={v}");
            }
            println!("\tlet a=p.as_slice().take({})", present.len());
            println!("\tif sw_next_number(present: a, next: {next})!={n}: return false");
            println!("\tif sw_finished(present: a, live: l.as_slice(), edit files: f.as_mut_slice())!={}: return false",r.finished.len());
            for (k, v) in r.finished.iter().enumerate() {
                println!("\tif f[{k}]!={v}: return false");
            }
            println!("\treturn true");
        }
    }
}
