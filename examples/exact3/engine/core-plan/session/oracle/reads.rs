include!("image.rs");

fn source_cases() {
    image::subscriptions();
    for flags in 0..32 {
        let v = image::read(flags);
        record("read_sources", 83, "", &[], &[flags], 0, &[v]);
    }
    for id in [0u64, 1, 2] {
        for deriving in [0u64, 1, 2, u32::MAX as u64] {
            for alias in 0..4 {
                for linked in 0..2 {
                    let v = image::derive(id as u32, deriving as u32, alias, linked == 1);
                    record("read_aliases", 84, "", &[], &[id, deriving, alias, linked], 0, &[v]);
                }
            }
        }
    }
}
