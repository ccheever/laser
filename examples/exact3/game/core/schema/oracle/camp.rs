// Append to a scratch copy of data.rs for access to Camp's private types.
#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("SCHEMA_ABI"));
}
include!(concat!(env!("SCHEMA_DIR"), "/oracle/adapter/shapes.rs"));

fn check_runs(id: u64, rows: Vec<Vec<u8>>) {
    let reg = Camp::registration();
    let (entry, shape) = reg.saved_column(id).unwrap();
    let mut header = data::Writer::new();
    shape.encode(&mut header);
    let mut caps = vec![];
    capacities(&shape, &mut caps);
    for chunk in [1, 63, 64, 65, 349, 350, 511, 512, 513, 699, 700] {
        if chunk > rows.len() {
            continue;
        }
        let src = rows[..chunk].concat();
        let mut writer = data::Writer::new();
        let n = reg
            .read_rows(id, chunk as u32, &src, &mut writer)
            .unwrap()
            .unwrap();
        let mut scratch = vec![0; src.len()];
        let r = gc::gc_registration_read_rows(
            header.as_bytes(),
            &caps,
            chunk as u32,
            &src,
            true,
            (entry.kind)(64).page_bytes(),
            64,
            &mut vec![0; 8 * caps.len()],
            &mut scratch,
        )
        .unwrap();
        assert_eq!(r.code, 0);
        assert_eq!(r.written as usize, n);
        assert_eq!(writer.as_bytes(), &scratch);
        println!("run {chunk} {n}");
    }
}

fn capture(s: &Sim) {
    let world = s.world();
    let packs = world
        .query::<&Pack>()
        .iter()
        .map(|(_, v)| encode(v))
        .collect::<Vec<_>>();
    let fighters = world
        .query::<&Fighter>()
        .iter()
        .map(|(_, v)| encode(v))
        .collect::<Vec<_>>();
    assert_eq!((packs.len(), fighters.len()), (700, 350));
    check_runs(Pack::ID, packs);
    check_runs(Fighter::ID, fighters);
}

fn main() {
    let mut s = Sim::new::<Camp>((), 2, Identity::default()).unwrap();
    s.hold_confirmation();
    capture(&s);
    s.step(3);
    let checkpoint = s.checkpoint();
    capture(&s);
    s.step(4);
    capture(&s);
    capture(&Sim::load::<Camp>(&s.save()).unwrap());
    s.restore(&checkpoint).unwrap();
    capture(&s);
    let mut opened = checkpoint.open();
    opened.step(4);
    s.step(4);
    capture(&opened);
    capture(&s);
    assert_eq!(opened.hash(), s.hash());
}
