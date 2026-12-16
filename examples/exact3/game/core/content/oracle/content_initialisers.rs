pub fn harvest() {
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
