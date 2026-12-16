// Appended in scratch to reach the two private resource types.
#[allow(unsafe_code, dead_code, unused_imports)]
mod k {
    include!(env!("GC_LISTS_ABI"));
}

fn compare(mb: u32, records: bool, src: &[u8]) {
    let size = mb << 20;
    assert_eq!(k::gc_integration_lists(src, records, size).unwrap(), 0);
    println!("{mb} {records} {} {}", src.len(), data::fnv1a(src));
}

fn main() {
    for mb in std::env::args().skip(1).map(|x| x.parse::<u32>().unwrap()) {
        let sim = Sim::new::<Lists>(mb, 1, Identity::default()).unwrap();
        let saved = sim.save();
        let loaded = Sim::load::<Lists>(&saved).unwrap();
        let w = loaded.world();
        let bytes = data::encode(&w.resource::<Bytes>().bytes);
        let records = data::encode(&w.resource::<Records>().records);
        let list = data::decode::<Vec<u8>>(&bytes).unwrap();
        let small = data::decode::<Vec<Small>>(&records).unwrap();
        assert_eq!(data::encode(&list), bytes);
        assert_eq!(data::encode(&small), records);
        compare(mb, false, &bytes);
        compare(mb, true, &records);
    }
    for n in [0_u32, 1, 2, 3, 255, 256, 1024] {
        let b = (0..n).map(|i| (i * 7) as u8).collect::<Vec<_>>();
        let s = (0..n / 3)
            .map(|i| Small { kind: i as u8, at: (i >> 8) as u16 })
            .collect::<Vec<_>>();
        for (records, wire) in [(false, data::encode(&b)), (true, data::encode(&s))] {
            let hex = wire.iter().map(|x| format!("{x:02x}")).collect::<String>();
            println!("prefix {records} {n} {hex}");
        }
    }
}
