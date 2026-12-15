#![allow(dead_code, unused_imports, unused_macros)]
include!(env!("STORE_TOOLS"));

mod pages {
    include!(env!("STORE_FALLBACK_CONTRACT"));
    fn pair(v: u64) -> String {
        format!("{},{}", v as u32, v >> 32)
    }
    pub fn observe() {
        let max = u64::MAX;
        for (own, alt) in [
            (1, max),
            (max, 1),
            (0xaaaa_aaaa_aaaa_aaaa, max),
            (0x8822, 0x1f1f),
            (3 << 62, 1 << 61),
            (1, 2),
            (0x5555, max),
        ] {
            let mut s = bound();
            for i in 0..64 {
                let e = s.spawn(());
                if (own >> i) & 1 != 0 {
                    s.insert(e, Dst(1));
                }
                if (alt >> i) & 1 != 0 {
                    s.insert(e, Src(2));
                }
            }
            let held = s.pages::<Dst>();
            let page = held.page(0).unwrap();
            for (start, end) in [(0, 64), (0, 0), (63, 64), (2, 62), (16, 32), (23, 23)] {
                let mut runs = [0; 64];
                let mut n = 0;
                page.for_each_run(start..end, |i, rows| {
                    assert!(rows.iter().all(|v| v.0 == rows[0].0));
                    runs[n] = i | ((i + rows.len()) << 8) | ((rows[0].0 as usize) << 16);
                    n += 1;
                });
                print!("backing,{},{},{start},{end},{n}", pair(own), pair(alt));
                for r in runs {
                    print!(",{r}");
                }
                for r in 0..64 {
                    print!(",{}", page.get(r).map_or(0, |v| v.0));
                }
                println!();
            }
        }
        for src in [max, max - 1, 0x101010101010101] {
            for pick in [0, max, 1, 0xaaaa_aaaa_aaaa_aaaa] {
                for old in [0, max, 0x1111_1111_1111_1111] {
                    for force in [false, true] {
                        let mut s = unbound();
                        for i in 0..64 {
                            let e = s.spawn(());
                            if (src >> i) & 1 != 0 {
                                s.insert(e, Src(2));
                            }
                            if (old >> i) & 1 != 0 {
                                s.insert(e, Dst(1));
                            }
                        }
                        if force {
                            s.work().inject(Fault::RewriteDerivedPresence);
                        }
                        s.work().reset();
                        let mut tested = 0;
                        s.derive_pages::<Src, Dst>(
                            Revision(0),
                            |_, _, w| w[0] = pick,
                            |v| Dst(v.0 + 2),
                            |_| {
                                tested += 1;
                                true
                            },
                            |v| Dst(v.0 + 2),
                        );
                        let c = s.work().counters();
                        let held = s.pages::<Dst>();
                        let mut written = 0;
                        for i in 0..64 {
                            if held.get(i).is_some_and(|v| v.0 == 4) {
                                written |= 1u64 << i;
                            }
                        }
                        println!(
                            "deriveops,{},{},{},{},{tested},{},{}",
                            pair(src),
                            pair(pick),
                            pair(old),
                            u32::from(force),
                            pair(written),
                            c.derived_presence_writes()
                        );
                    }
                }
            }
        }
    }
}

pub fn observe() {
    pages::observe();
    for copies in [1, 2, 63, 64, 65, 129] {
        let s = store(64, 128);
        for key in [0, 1, 63, 64, 65, 127, 128] {
            for _ in 0..copies {
                s.columns()[0].watch(key);
            }
        }
        assert_eq!(s.require_mut::<Place>(s.at(1).unwrap()).0, 1);
        assert!(s.wrote().is_empty());
        s.query::<&mut Place>().for_each_run(|_, rows| {
            for p in rows {
                p.0 += 3;
            }
        });
        let events = s.wrote();
        print!("watchops,{copies},{}", events.len());
        for e in events {
            assert_eq!(e.before, Some(e.index.to_le_bytes().to_vec()));
            assert_eq!(e.after, Some((e.index + 3).to_le_bytes().to_vec()));
            print!(",{}", e.index);
        }
        println!();
    }
}
