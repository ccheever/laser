// Audit edges, run on stock Rust and on Rust over K: the query-collected
// load charge across Vec growth, and forged handles in every live relation
// operation. Forged handles include the all-ones one, which a sentinel
// could confuse with absence. Panics are results too.

fn quiet<T>(f: impl FnOnce() -> T) -> Result<T, &'static str> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|_| "panic")
}

#[cfg(debug_assertions)]
fn fan(n: usize, from: u32, fault: Option<HierFault>) -> String {
    let mut sim = empty(None).unwrap();
    sim.edit(|w| {
        for _ in 0..from {
            let e = w.spawn(());
            w.despawn(e);
        }
        let root = w.spawn((Transform(Pose::IDENTITY), Node(0)));
        for i in 1..n {
            let c = w.spawn(Node(i as u32));
            w.set_parent(c, Some(root)).unwrap();
        }
    });
    let saved = sim.save();
    let loaded = match fault {
        Some(f) => Sim::load_hier_seeded::<Empty>(&saved, f),
        None => Sim::load::<Empty>(&saved),
    };
    match loaded {
        Ok(s) => format!("ok {:?}", s.hier_work()),
        Err(e) => format!("err {}", text(e)),
    }
}

#[cfg(debug_assertions)]
fn load_work() {
    let mut sizes: Vec<usize> = (0..=40).collect();
    sizes.extend([63, 64, 65, 127, 128, 129, 255, 256, 257, 500, 1000, 1025]);
    for n in sizes {
        for (name, fault) in [
            ("query", Some(HierFault::CollectedByQuery)),
            ("plain", None),
            ("index", Some(HierFault::ReachedByIndex)),
        ] {
            println!("load {name} n={n} {}", fan(n, 0, fault));
        }
    }
    for from in [1, 3, 5000] {
        for n in [1, 4, 5, 9] {
            let f = Some(HierFault::CollectedByQuery);
            println!("load far {from} n={n} {}", fan(n, from, f));
        }
    }
}

/// Root r with children a, b, c, and a lone e, all posed.
fn scene() -> (Sim, [Entity; 5]) {
    let mut sim = empty(None).unwrap();
    let ids = sim.edit(|w| {
        let mut p = |x: f32| w.spawn((Transform(pose([x, 1.0, 0.0], Quat::IDENTITY, [1.0; 3])), Node(x as u32)));
        let ids = [p(1.0), p(2.0), p(3.0), p(4.0), p(5.0)];
        for &c in &ids[1..4] {
            w.set_parent(c, Some(ids[0])).unwrap();
        }
        ids
    });
    (sim, ids)
}

fn describe(sim: &Sim, ids: &[Entity]) -> String {
    let w = sim.world();
    let mut s = String::new();
    for &id in ids {
        let mut alt = w.children(id);
        let alternate: Vec<_> = (0..6).map(|i| if i % 2 == 0 { alt.next() } else { alt.next_back() }).collect();
        s += &format!(
            "[{:?} {:?} {:?} {:?} {:?} {:?}]",
            w.parent(id),
            w.children(id).take(8).collect::<Vec<_>>(),
            w.children(id).rev().take(8).collect::<Vec<_>>(),
            alternate,
            w.descendants(id).take(12).collect::<Vec<_>>(),
            w.alive(id),
        );
    }
    s
}

fn forged_case(f: Entity, target: usize, mask: u32, op: u32) -> String {
    let (mut sim, ids) = scene();
    let t = ids[target];
    let r = quiet(|| {
        sim.edit(|w| {
            let l = [w.parent(t), None, None, w.children(t).next(), w.children(t).next_back()];
            let mut row = l;
            // Keep the real siblings of a middle child unless forged.
            if target == 2 {
                row[1] = Some(ids[1]);
                row[2] = Some(ids[3]);
            }
            for (i, x) in row.iter_mut().enumerate() {
                if mask >> i & 1 != 0 {
                    *x = Some(f);
                }
            }
            w.forge_links(t, row);
        })
    });
    if r.is_err() {
        return "forge panic".into();
    }
    let (b, e) = (ids[2], ids[4]);
    // A break whose subtree reaches a forged first child with index
    // u32::MAX makes the reference grow Epochs::at to 2^32 entries (16 GiB,
    // over a minute). Operations 4, 5, 8 and 9 can break the target whose
    // first child is forged; they are left out on both sides alike there.
    // K takes the one epoch slot the owner lends, so the size is no K limit.
    let heavy = f.index == u32::MAX && mask & 8 != 0 && matches!(op, 4 | 5 | 8 | 9);
    if heavy {
        return "left out: the reference allocates 16 GiB".into();
    }
    let out = quiet(|| match op {
        0 => String::new(),
        1 => sim.edit(|w| format!("{:?} {:?} {:?}", w.pose_now(t), w.pose_now(ids[0]), w.pose_now(f))),
        2 => {
            sim.step(1);
            format!("{:?} {:?} {:?}", poses(&sim), sim.hier_work(), sim.world().changed_subtrees(Revision::default()))
        }
        3 => match Sim::load::<Empty>(&sim.save()) {
            Ok(s) => format!("loaded {} {}", s.hash(), describe(&s, &ids)),
            Err(e) => format!("refused {}", text(e)),
        },
        4 => sim.edit(|w| format!("{:?}", w.set_parent(t, None).map_err(text))),
        5 => sim.edit(|w| format!("{:?}", w.set_parent(t, Some(e)).map_err(text))),
        6 => sim.edit(|w| format!("{:?}", w.set_parent(b, Some(t)).map_err(text))),
        7 => sim.edit(|w| format!("{:?}", w.set_parent(e, Some(t)).map_err(text))),
        8 => sim.edit(|w| format!("{:?}", w.set_parent_keep_world(t, None).map_err(text))),
        9 => sim.edit(|w| format!("{:?}", w.set_parent_keep_world(t, Some(e)).map_err(text))),
        10 => sim.edit(|w| format!("{:?}", w.despawn(t))),
        11 => sim.edit(|w| format!("{:?}", w.despawn(ids[0]))),
        12 => sim.edit(|w| format!("{:?}", w.set_parent(t, Some(f)).map_err(text))),
        _ => sim.edit(|w| format!("{:?}", w.set_parent(f, Some(t)).map_err(text))),
    });
    let after = quiet(|| describe(&sim, &ids));
    let step = quiet(|| {
        sim.step(1);
        format!("{:?} {:?}", poses(&sim), sim.hier_work())
    });
    format!("{out:?} {after:?} {step:?}")
}

fn forged() {
    let all_ones = Entity { index: u32::MAX, generation: u32::MAX };
    let low = Entity { index: 0, generation: u32::MAX };
    let mut cases: Vec<(Entity, usize, u32)> = Vec::new();
    for target in [0, 2] {
        cases.extend((0..32).map(|m| (all_ones, target, m)));
    }
    cases.extend([0, 1, 2, 4, 6, 8, 16, 24, 31].map(|m| (all_ones, 4, m)));
    cases.extend([1, 2, 4, 8, 16, 31].map(|m| (low, 2, m)));
    let only = std::env::var("TREE_EDGES_ONLY").unwrap_or_default();
    for (f, target, mask) in cases {
        for op in 0..14 {
            if !only.is_empty() && only != format!("{} {target} {mask} {op}", f.generation) {
                continue;
            }
            println!("forged {f:?} t{target} m{mask} op{op} {}", forged_case(f, target, mask, op));
        }
    }
}

fn edges() {
    // Development runs may select one part; the check runs both.
    let part = std::env::var("TREE_EDGES").unwrap_or_default();
    if part == "none" {
        return;
    }
    if std::env::var_os("TREE_EDGES_LOUD").is_none() {
        std::panic::set_hook(Box::new(|_| {}));
    }
    #[cfg(debug_assertions)]
    if part != "forged" {
        load_work();
    }
    if part != "load" {
        forged();
    }
    let _ = std::panic::take_hook();
}

// Data for Links and the debug WorldMatrix, which K now encodes, decodes,
// skips, shapes and describes (tree/codec.lsrk). The description holds both
// shapes and abouts; forged saves reach K's plan of a Links record saved
// with its fields in another order or one missing, and K's Invalid text.
fn codec_load(name: &str, bytes: &[u8], ids: &[Entity]) {
    match Sim::load::<Empty>(bytes) {
        Ok(s) => println!("codec {name} loaded {} {}", s.hash(), describe(&s, ids)),
        Err(e) => println!("codec {name} refused {e:?} {}", text(&e)),
    }
}

fn codec_find(hay: &[u8], needle: &[u8]) -> usize {
    let at: Vec<usize> = (0..=hay.len() - needle.len()).filter(|&i| hay[i..].starts_with(needle)).collect();
    assert_eq!(at.len(), 1, "the forged part occurs once");
    at[0]
}

fn codec_saves() {
    use exact_game_core::data::{self, fnv1a, Shape, Writer};
    let (sim, ids) = scene();
    let links = fnv1a(b"exact.links");
    let saved = Sim::describe::<Empty>();
    let shape = saved.columns.iter().find(|c| c.0 == links).expect("Links is saved").1.clone();
    let wire = |s: &Shape| {
        let mut w = Writer::new();
        s.encode(&mut w);
        w.into_bytes()
    };
    // Each row as the save holds it: entities in a relation, by index.
    let w = sim.world();
    let mut rows: Vec<(u32, [Option<Entity>; 5])> = Vec::new();
    for &e in &ids {
        let parent = w.parent(e);
        let kids: Vec<Entity> = w.children(e).collect();
        if parent.is_none() && kids.is_empty() {
            continue;
        }
        let (prev, next) = match parent {
            Some(p) => {
                let s: Vec<Entity> = w.children(p).collect();
                let i = s.iter().position(|x| *x == e).unwrap();
                (i.checked_sub(1).map(|j| s[j]), s.get(i + 1).copied())
            }
            None => (None, None),
        };
        rows.push((e.index, [parent, prev, next, kids.first().copied(), kids.last().copied()]));
    }
    rows.sort_by_key(|r| r.0);
    let column = |order: &[usize]| {
        let mut w = Writer::new();
        let mut runs: Vec<(u32, u32)> = Vec::new();
        for (index, _) in &rows {
            match runs.last_mut() {
                Some((s, n)) if *s + *n == *index => *n += 1,
                _ => runs.push((*index, 1)),
            }
        }
        w.len(runs.len());
        for (s, n) in runs {
            w.u32(s);
            w.u32(n);
        }
        let head = w.as_bytes().len();
        for (_, row) in &rows {
            for &i in order {
                w.raw(&data::encode(&row[i]));
            }
        }
        (w.into_bytes(), head)
    };
    let bytes = sim.save_uncompressed();
    let (plain, head) = column(&[0, 1, 2, 3, 4]);
    let at = codec_find(&bytes, &plain);
    assert_eq!(bytes[at - 4..at], (plain.len() as u32).to_le_bytes());
    let shape_at = codec_find(&bytes, &wire(&shape));
    let forge = |fields: &[usize], flag: Option<u8>| {
        let Shape::Record(mut r) = shape.clone() else { panic!("Links is a record") };
        r.fields = fields.iter().map(|&i| r.fields[i].clone()).collect();
        let (mut rows, _) = column(fields);
        if let Some(f) = flag {
            rows[head] = f;
        }
        let mut out = bytes[..shape_at].to_vec();
        out.extend(wire(&Shape::Record(r)));
        out.extend(&bytes[shape_at + wire(&shape).len()..at - 4]);
        out.extend((rows.len() as u32).to_le_bytes());
        out.extend(&rows);
        out.extend(&bytes[at + plain.len()..]);
        out
    };
    codec_load("plain", &forge(&[0, 1, 2, 3, 4], None), &ids);
    codec_load("reordered", &forge(&[4, 3, 2, 1, 0], None), &ids);
    codec_load("rotated", &forge(&[1, 2, 3, 4, 0], None), &ids);
    codec_load("without last", &forge(&[0, 1, 2, 3], None), &ids);
    codec_load("without parent", &forge(&[1, 2, 3, 4], None), &ids);
    codec_load("one field", &forge(&[3], None), &ids);
    for flag in [2u8, 0xff] {
        codec_load(&format!("flag {flag}"), &forge(&[0, 1, 2, 3, 4], Some(flag)), &ids);
        codec_load(&format!("reordered flag {flag}"), &forge(&[4, 3, 2, 1, 0], Some(flag)), &ids);
    }
}

fn codec() {
    use exact_game_core::data::{self, Data, Reader};
    println!("codec description {:?}", authoring::describe::<Empty, ()>());
    println!("codec shapes {:?}", Sim::describe::<Empty>().columns);
    #[cfg(debug_assertions)]
    {
        println!("codec matrix shape {:?}", WorldMatrix::shape());
        let mut about = vec![WorldMatrix::about()];
        while let Some(a) = about.pop() {
            match a {
                data::About::Record(n, f) => {
                    println!("codec matrix about {n} {:?} {} {}", f.form, f.fields.len(), std::ptr::eq(f.marked, &data::DESCRIBED));
                    for t in f.fields {
                        println!("codec matrix told {:?} {}", t.unit, t.default.is_some());
                        about.push((t.about)());
                    }
                }
                data::About::Items(f) => {
                    println!("codec matrix items");
                    about.push(f());
                }
                data::About::Plain => println!("codec matrix plain"),
                _ => println!("codec matrix other"),
            }
        }
        let odd = [0.0, -0.0, 1.5, f32::INFINITY, f32::NEG_INFINITY, f32::NAN, f32::MIN_POSITIVE, -7.25e9];
        let m = WorldMatrix(std::array::from_fn(|i| std::array::from_fn(|j| odd[(i * 5 + j * 3) % 8])));
        let bytes = data::encode(&m);
        println!("codec matrix bytes {bytes:02x?}");
        for cut in 0..=bytes.len() {
            let got = data::decode::<WorldMatrix>(&bytes[..cut]).map(|m| m.0.map(|r| r.map(f32::to_bits)));
            let mut r = Reader::new(&bytes[..cut]);
            println!("codec matrix cut {cut} {got:?} {:?} {}", WorldMatrix::skip(&mut r), r.position());
        }
    }
    codec_saves();
}
