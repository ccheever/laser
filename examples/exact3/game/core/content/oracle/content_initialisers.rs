pub fn harvest() {
    #[cfg(not(content_adapter))]
    let wire = {
        let mut writer = data::Writer::new();
        <authoring::Description as data::Data>::shape().encode(&mut writer);
        writer.into_bytes()
    };
    #[cfg(content_adapter)]
    let wire = {
        let mut dst = vec![0; 4096];
        let n = crate::closed_game::gc_content_description_shape(
            &mut vec![0; 8192], &mut vec![0; 8192], &mut dst).unwrap();
        assert_ne!(n, 0);
        dst.truncate(n as usize);
        dst
    };
    println!("description_shape {}", crate::hex(&wire));
    for (n,tick) in [(1,0),(8,2),(127,4),(1024,5)] { capture_load(n,tick); }
    #[cfg(not(content_adapter))]
    let description = authoring::describe::<Supplied, ()>().unwrap();
    #[cfg(content_adapter)]
    let description = authoring::describe_resources::<Supplied>(list(), &[2, 3]).unwrap();
    println!("resource_info {} {}", description.digest(), crate::hex(&description.export()));
    for size in [1, 8, 1024, 8192] {
        let (source, a, b) = source(size);
        let mut sim = start::<0>(&source, a);
        edit(&mut sim, Blob::ID, b, 5).unwrap();
        let work = sim.content_work();
        sim.step(5);
        let first = value(&sim);
        sim.step(1);
        println!(
            "life {size} {} {a} {b} {first} {} {} {} {} {}",
            Blob::ID,
            value(&sim),
            work.decoded,
            work.hashed,
            work.encoded,
            work.resolutions
        );
    }
    let (source, a, b) = source(8);
    let mut sim = start::<0>(&source, a);
    for digest in [b, a, b, a] {
        edit(&mut sim, Blob::ID, digest, 0).unwrap();
    }
    let loaded = Sim::load_with::<Supplied>(&sim.save(), &source).unwrap();
    let mut seeded = source.clone();
    seeded.seed_duplicate_resolutions();
    let other = Sim::load_with::<Supplied>(&sim.save(), &seeded).unwrap();
    println!(
        "reuse {a} {b} {} {}",
        loaded.content_work().resolutions,
        other.content_work().resolutions
    );
    let mut iter = |id, digest| {
        let (err, _) = refused!(edit(&mut sim, id, digest, 7), Refused::Content);
        err.data.code
    };
    let bad = source.add(vec![0xff]);
    let (no_source, _) = refused!(
        Sim::new::<Supplied>((), 7, Identity::default()),
        SimError::InitialContent
    );
    let (no_start, _) = refused!(
        Sim::new_with::<Supplied>((), 7, Identity::default(), &source, &[]),
        SimError::InitialContent
    );
    let (wrong, _) = refused!(
        Sim::new::<WrongArgs>((), 0, Identity::default()),
        SimError::InitialContent
    );
    let mut computed = Sim::new::<Computed>(8, 7, Identity::default()).unwrap();
    let (immutable, _) = refused!(edit(&mut computed, Blob::ID, b, 1), Refused::Content);
    println!(
        "gates {} {} {} {} {} {} {}",
        no_source.data.code,
        no_start.data.code,
        iter(Blob::ID, 1),
        iter(Blob::ID, bad),
        immutable.data.code,
        iter(Seen::ID, b),
        wrong.data.code
    );
    let (changed, _) = refused!(
        Sim::new_with::<Resolver<1>>((), 0, Identity::default(), &source, &[(Blob::ID, b)]),
        SimError::InitialContent
    );
    let (refused, _) = refused!(
        Sim::new_with::<Resolver<2>>((), 0, Identity::default(), &source, &[(Blob::ID, b)]),
        SimError::InitialContent
    );
    let Argument::Unsigned(actual) = changed.data.arguments[3] else {
        unreachable!()
    };
    println!(
        "resolver {b} {} {actual} {}",
        changed.data.code, refused.data.code
    );
    println!("budget {}", data::CONTENT_BYTES);
}

fn capture_load(n: usize, tick: u64) {
    let (source, a, b) = source(n);
    let mut game = start::<0>(&source, a);
    edit(&mut game, Blob::ID, b, tick).unwrap();
    let save = game.save();
    let first = encode(&Blob(vec![17; n]));
    let second = encode(&Blob(vec![29; n]));
    let mut words = [0u64; 10];
    #[cfg(not(content_adapter))]
    let missing = {
        fn observe(sim: &Sim, dst: &mut [u64]) {
            let bytes = &sim.world().resource::<Blob>().0;
            dst[0] = Sim::inspect(&sim.save()).unwrap().content[0].1;
            dst[1] = bytes.len() as u64;
            dst[2] = bytes.iter().fold(0u64, |v, b| v.wrapping_mul(257).wrapping_add(u64::from(*b)));
        }
        let partial = Content::default();
        partial.add(first.clone());
        let Err(LoadError::Content(err)) = Sim::load_with::<Supplied>(&save, &partial) else { panic!() };
        let mut loaded = Sim::load_with::<Supplied>(&save, &source).unwrap();
        loaded.hold_confirmation();
        let checkpoint = loaded.checkpoint();
        observe(&loaded, &mut words);
        loaded.step(tick + 1);
        observe(&loaded, &mut words[3..]);
        loaded.restore(&checkpoint).unwrap();
        observe(&loaded, &mut words[6..]);
        words[9] = loaded.content_work().resolutions;
        err.data.code[1..].parse::<u32>().unwrap()
    };
    #[cfg(content_adapter)]
    let missing = {
        let pending = [tick, Blob::ID, b];
        let mut storage = vec![0; first.len() + second.len()];
        let mut scratch = vec![0; first.len()];
        let missing = crate::closed_game::gc_content_restore_blob(
            Blob::ID, &save, &first, &[], &pending, &mut storage, &mut scratch, &mut words
        ).unwrap();
        assert_eq!(words, [0; 10]);
        assert_eq!(crate::closed_game::gc_content_restore_blob(
            Blob::ID, &save, &first, &second, &pending, &mut storage, &mut scratch, &mut words
        ).unwrap(), 0);
        missing
    };
    print!("capture_load {} {n} {tick} {b} {} {missing}", Blob::ID, crate::hex(&save));
    for v in words { print!(" {v}"); }
    println!();
}
