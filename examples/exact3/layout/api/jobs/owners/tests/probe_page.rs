include!(env!("JOB_BINDING"));

fn main() {
    let count: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut session = host::Session::new(1).unwrap();
    let mut key = 0x7f1d_e926_5324_93bbu64;
    for i in 0..count {
        key ^= key << 13;
        key ^= key >> 7;
        key ^= key << 17;
        let (index, generation, kind) = (key as u32, (key >> 32) as u32, (i % 3) as u32);
        session.create(0).unwrap();
        assert_eq!(session.la_jobs_capture_probe(0, index, generation, kind).unwrap(), 1);
        for stage in 1..=3 {
            let mut row = [0; 3];
            assert_eq!(session.la_jobs_ask_probe(0, &mut row).unwrap(), stage);
            assert_eq!(row, [index.into(), generation.into(), kind.into()]);
        }
        session.destroy(0).unwrap();
    }
    println!("{count}");
}
