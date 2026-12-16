// Rust's answers on forged rows and around Vec growth, for the K replay.
// A forged row may name Entity(u32::MAX, u32::MAX), whose bits equal the
// all-ones word, so every handle here is written with its presence.

fn pair(e: Option<Entity>) -> String {
    format!("{} {}", word(e), e.is_some() as u8)
}

/// Root r with children a, b, c in order, and a lone e.
fn forged_scene() -> (Sim, [Entity; 5]) {
    let mut sim = empty(None).unwrap();
    let ids = sim.edit(|w| {
        let ids = [0, 1, 2, 3, 4].map(|i| w.spawn(Node(i)));
        for &c in &ids[1..4] {
            w.set_parent(c, Some(ids[0])).unwrap();
        }
        ids
    });
    (sim, ids)
}

/// The rows of the scene, checked against the public reads.
fn scene_rows(sim: &Sim, ids: [Entity; 5]) -> [[Option<Entity>; 5]; 5] {
    let [r, a, b, c, _] = ids.map(Some);
    let rows = [
        [None, None, None, a, c],
        [r, None, b, None, None],
        [r, a, c, None, None],
        [r, b, None, None, None],
        [None; 5],
    ];
    let w = sim.world();
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(w.parent(ids[i]), row[0]);
        assert_eq!(w.children(ids[i]).next(), row[3]);
        assert_eq!(w.children(ids[i]).next_back(), row[4]);
    }
    assert_eq!(w.children(ids[0]).collect::<Vec<_>>(), ids[1..4].to_vec());
    rows
}

/// The derive Links had in hier.rs (crate-private there), on the same
/// fields and Rust name: stock Rust's Data for a row, which K's codec
/// (tree/codec.lsrk) now provides in its place.
#[derive(Clone, Copy, Data)]
#[data(name = "exact.links")]
struct Links {
    parent: Option<Entity>,
    prev: Option<Entity>,
    next: Option<Entity>,
    first: Option<Entity>,
    last: Option<Entity>,
}

fn forged_reads() {
    let mut distinct: Vec<[Option<Entity>; 5]> = Vec::new();
    let all_ones = Entity { index: u32::MAX, generation: u32::MAX };
    let low = Entity { index: 0, generation: u32::MAX };
    let mut cases: Vec<(Entity, usize, u32)> = Vec::new();
    for target in [0, 2] {
        cases.extend((0..32).map(|m| (all_ones, target, m)));
    }
    cases.extend([1, 2, 4, 8, 16, 31].map(|m| (all_ones, 4, m)));
    cases.extend([1, 8, 16, 31].map(|m| (low, 2, m)));
    for (forged, target, mask) in cases {
        let (mut sim, ids) = forged_scene();
        let mut rows = scene_rows(&sim, ids);
        for (i, x) in rows[target].iter_mut().enumerate() {
            if mask >> i & 1 != 0 {
                *x = Some(forged);
            }
        }
        sim.edit(|w| w.forge_links(ids[target], rows[target]));
        for row in rows {
            if !distinct.contains(&row) {
                distinct.push(row);
            }
        }
        let w = sim.world();
        let mut line = String::from("f");
        for (i, row) in rows.iter().enumerate() {
            let present = row.iter().enumerate().fold(0, |m, (j, x)| m | (x.is_some() as u32) << j);
            line += &format!(" {}", word(Some(ids[i])));
            for x in row {
                line += &format!(" {}", word(*x));
            }
            line += &format!(" {present}");
        }
        for &top in &ids {
            line += &format!(" {}", pair(w.parent(top)));
            for pattern in [0u32, 0b10101] {
                let mut cursor = w.children(top);
                for step in 0..5 {
                    let got = match pattern >> step & 1 {
                        0 => cursor.next(),
                        _ => cursor.next_back(),
                    };
                    line += &format!(" {}", pair(got));
                }
            }
            let below: Vec<_> = w.descendants(top).take(12).collect();
            line += &format!(" {}", below.len());
            for i in 0..12 {
                line += &format!(" {}", word(below.get(i).copied()));
            }
        }
        println!("{line}");
    }
    // Each distinct row of those scenes: its handles, presence and bytes.
    for row in distinct {
        let [parent, prev, next, first, last] = row;
        let bytes = data::encode(&Links { parent, prev, next, first, last });
        let present = row.iter().enumerate().fold(0, |m, (j, x)| m | (x.is_some() as u32) << j);
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        let words: Vec<String> = row.iter().map(|x| word(*x).to_string()).collect();
        println!("e {} {present} {hex}", words.join(" "));
    }
}

/// One root and n-1 children: Rust's checked work for a load collected by
/// query, and for a plain load of the same save.
#[cfg(debug_assertions)]
fn load_charges() {
    for n in [2usize, 3, 4, 5, 6, 7, 8, 9, 15, 16, 17, 31, 32, 33] {
        let mut sim = empty(None).unwrap();
        sim.edit(|w| {
            let root = w.spawn(Node(0));
            for i in 1..n {
                let c = w.spawn(Node(i as u32));
                w.set_parent(c, Some(root)).unwrap();
            }
        });
        let saved = sim.save();
        let query = Sim::load_hier_seeded::<Empty>(&saved, HierFault::CollectedByQuery).unwrap();
        let plain = Sim::load::<Empty>(&saved).unwrap();
        println!("q {n} {} {}", query.hier_work().checked, plain.hier_work().checked);
    }
}

/// The capacity std gives a Vec collected from an iterator with no size
/// hint, for an element the size of a query row.
fn capacities() {
    type Row = (Entity, [Option<Entity>; 5]);
    let row: Row = (Entity::default(), [None; 5]);
    let mut sizes: Vec<usize> = (0..=70).collect();
    sizes.extend([127, 128, 129, 255, 256, 257, 511, 512, 513, 1023, 1024, 1025, 4097]);
    for n in sizes {
        let mut left = n;
        let rows: Vec<Row> = std::iter::from_fn(|| {
            left = left.checked_sub(1)?;
            Some(row)
        })
        .collect();
        println!("k {n} {}", rows.capacity());
    }
}
