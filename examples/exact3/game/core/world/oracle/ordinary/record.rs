mod twins;
use exact_game_core::{Entity, Identity, Settings, Sim};
use twins::{Count, Layout, Shown, Twins, LAYOUTS};

fn collect<const DENSE: bool>(layout: Layout) -> Vec<u32> {
    let mut sim = Sim::new::<Twins<DENSE>>(layout, 5, Identity::default()).unwrap();
    let mut old = Vec::<Entity>::new();
    let mut tape = vec![layout.n, layout.holes as u32, layout.empty as u32];
    let mut last = 0;
    for tick in [0, 1, 2, 36, 37, 38] {
        sim.step(tick - last);
        last = tick;
        sim.present(&Settings::default());
        let looks = sim.looks();
        let live: Vec<_> = sim.world().query::<&Count>().iter().map(|(e, _)| e).collect();
        tape.extend([tick as u32, live.len() as u32]);
        for e in &live {
            let current = looks.get::<Shown>(*e).unwrap();
            let prior = looks.before::<Shown>(*e);
            tape.extend([e.index, e.generation, current.0, u32::from(prior.is_some()),
                         prior.map_or(0, |v| v.0)]);
        }
        for e in old {
            if !sim.world().alive(e) {
                assert!(looks.get::<Shown>(e).is_none());
            }
        }
        old = live;
    }
    tape
}

fn main() {
    let source = std::fs::read_to_string("../dense/dense.txt").unwrap();
    let mut digests = 0;
    for line in source.lines().filter(|s| s.starts_with("digest ")) {
        let mut words = line.split_whitespace().skip(1);
        let ticks = words.next().unwrap().parse().unwrap();
        let expected: u64 = words.next().unwrap().parse().unwrap();
        assert_eq!(twins::digest::<false>(ticks), expected);
        digests += 1;
    }
    assert_eq!(digests, 6);
    for (i, layout) in [Layout::of(0, false, false), LAYOUTS[0], Layout::of(2, false, false),
                        Layout::of(11, true, false), LAYOUTS[1], LAYOUTS[2]].into_iter().enumerate() {
        let ordinary = collect::<false>(layout);
        assert_eq!(ordinary, collect::<true>(layout));
        let data: Vec<_> = ordinary.iter().flat_map(|x| x.to_le_bytes()).collect();
        println!("{} {} bytes", layout.n, data.len());
        std::fs::write(format!("shown-{i}.bin"), data).unwrap();
    }
}
