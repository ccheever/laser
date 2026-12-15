// Included beside the original private functions in a scratch test crate.
// The harness only supplies arguments and observes the stock Rust results.
#[test]
fn aim_oracle() {
    for i in (0..=90).chain([u32::MAX]) {
        println!("AIM map {i} {} {}", map_kind(i), map_role(i));
    }
    for kind in [0, 5, 6, 7, 22, 23, 99] {
        for lazy in [None, Some(false), Some(true)] {
            for access in [false, true] {
                let mut t = exact_core_scene::Tables::default();
                t.items.push(exact_core_scene::Item {
                    node: exact_core_scene::Node {
                        node: 1,
                        kind,
                        flags: 3,
                        ..Default::default()
                    },
                    children: vec![],
                });
                t.sides.roles.insert(
                    1,
                    (
                        exact_core_scene::Authored {
                            node: 1,
                            role: kind,
                            state: 7,
                            value: 8,
                        },
                        String::new(),
                    ),
                );
                let images: Vec<_> = lazy
                    .into_iter()
                    .map(|lazy| exact_apple_session::ImageNodeRow {
                        node: 1,
                        kind: 2,
                        source: "symbol:star".into(),
                        fit: 0,
                        extend: 0,
                        tint: None,
                        tint_role: None,
                        symbol_rendering: 0,
                        palette: None,
                        lazy,
                    })
                    .collect();
                let r = convert_tables(t, &images, &[], access).unwrap();
                let n = r.items[0].node;
                let a = r.sides.roles[&1].0;
                println!(
                    "AIM project {kind} {} {} {access} {} {} {} {} {}",
                    lazy.is_some(),
                    lazy.unwrap_or(false),
                    n.kind,
                    n.flags,
                    a.role,
                    a.state,
                    a.value
                );
            }
        }
    }
    for kind in [1, 2] {
        for n in 0..=4 {
            for has in [false, true] {
                let palette = vec![[11, 12, 13], [21, 22, 23], [31, 32, 33], [41, 42, 43]];
                let row = exact_apple_session::ImageNodeRow {
                    node: 42,
                    kind,
                    source: "symbol:star".into(),
                    fit: 0,
                    extend: 0,
                    tint: has.then_some([71, 72]),
                    tint_role: Some(1),
                    symbol_rendering: 0,
                    palette: Some((&palette[..n]).into()),
                    lazy: false,
                };
                let t = convert_tables(Default::default(), &[row], &[], false).unwrap();
                let style = t.sides.imagery.get(&42);
                let v = style.map(|(r, _)| *r).unwrap_or_default();
                let words = [
                    v.node,
                    v.fit,
                    v.extend,
                    v.tint,
                    v.light,
                    v.dark,
                    v.symbol_ink,
                    v.symbol_rendering,
                    v.palette_count,
                    v.palette_1_light,
                    v.palette_1_dark,
                    v.palette_1_role,
                    v.palette_2_light,
                    v.palette_2_dark,
                    v.palette_2_role,
                    v.palette_3_light,
                    v.palette_3_dark,
                    v.palette_3_role,
                ];
                println!(
                    "AIM style {kind} {n} {has} {} {}",
                    style.is_some() as u32,
                    words
                        .iter()
                        .map(u32::to_string)
                        .collect::<Vec<_>>()
                        .join(" ")
                );
            }
        }
    }
    let plan = contract::compile(include_str!("../tests/scroll/app.contract"))
        .unwrap()
        .encode();
    struct Measure;
    impl Platform for Measure {
        fn measure(&self, text: &str, size: f32, width: f32) -> Metrics {
            Metrics {
                width: (text.len() as f32 * size).min(width),
                height: size,
                baseline: size,
            }
        }
    }
    let mut e =
        exact_apple_session::core_engine(&plan, 28, Box::new(Measure), DEFAULT_VIEWPORT).unwrap();
    e.open("/").unwrap();
    let mut scene = CoreImageScene::new(28).unwrap();
    let r = scene.take(&mut e).unwrap().unwrap();
    let h = r.header;
    let a = Acknowledgement::new(h.session, h.revision, h.generation);
    let inner = scene.inner_flight.unwrap();
    println!(
        "AIM take {} {} {} {} {} {} {}",
        h.session,
        h.revision,
        h.generation,
        inner.session,
        inner.revision,
        inner.generation,
        scene.take(&mut e).unwrap().is_none()
    );
    for ready in [true, false] {
        for id in [27, 28, 29] {
            for rev in [0, h.revision, h.revision + 1] {
                for gen in [0, h.generation, h.generation + 1] {
                    let v = scene
                        .check_flight(Acknowledgement::new(id, rev, gen))
                        .err()
                        .unwrap_or(Verdict::Accepted);
                    println!(
                        "AIM flight {ready} {id} {rev} {gen} {} {}",
                        v as u32,
                        scene.inner_revision(rev).unwrap_or(0)
                    );
                }
            }
        }
        if ready {
            println!("AIM ack {}", scene.acknowledge(&mut e, a) as u32);
        }
    }
    let s = scene.producer.snapshot();
    let mut seen = [false, false];
    for id in s.all_reading_order() {
        let item = s.item(id).unwrap();
        let flags = item.node.flags;
        let bit = usize::from(flags & 8 != 0);
        if seen[bit] {
            continue;
        }
        seen[bit] = true;
        for revision in [0, h.revision, h.revision + 1] {
            for gen in [item.node.generation, item.node.generation + 1] {
                let target = exact_core_scene::Target::new(revision, id, gen);
                let result = scene.scroll_target::<false>(&e, target).unwrap();
                println!(
                    "AIM target {revision} {} {} {gen} {} {flags} {result}",
                    h.revision,
                    s.inert(id),
                    item.node.generation
                );
            }
        }
    }
    assert!(seen.iter().all(|b| *b));
}
