fn probe(entry: &str) -> String {
    match entry {
        "gv_workers_step" => {
            let mut k: kept::Kept = Default::default();
            k.grow(1, || None, || Ok(()));
            k.count().to_string()
        }
        "gv_join_step" => {
            let mut t = thread_join::ThreadJoin::new(std::thread::spawn(|| {}));
            t.collect(None, None).unwrap().is_some().to_string()
        }
        _ => unreachable!(),
    }
}
