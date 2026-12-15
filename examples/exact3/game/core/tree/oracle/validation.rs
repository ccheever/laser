include!("broken.rs");

fn validation() {
    // A forged dead Entity can have the same bits as the internal None
    // sentinel. A neighbor can see that field before its owner is checked.
    const BAD: Option<Entity> = Some(Entity { index: u32::MAX, generation: u32::MAX });
    let extra: &[(&str, Forged)] = &[
        ("orphan sibling", |e, _| {
            vec![(0, [None, None, Some(e[1]), None, None])]
        }),
        ("missing last", |e, _| {
            vec![(0, [None, None, None, Some(e[1]), None])]
        }),
        ("not listed", |e, _| {
            vec![
                (0, [None, None, None, Some(e[1]), Some(e[1])]),
                (1, [Some(e[0]), None, None, None, None]),
                (2, [Some(e[0]), None, None, None, None]),
            ]
        }),
        ("back only", |e, _| {
            vec![
                (0, [None, None, None, Some(e[1]), Some(e[2])]),
                (1, [Some(e[0]), None, None, None, None]),
                (2, [Some(e[0]), Some(e[1]), None, None, None]),
            ]
        }),
        ("dead last", |e, g| {
            vec![(0, [None, None, None, Some(e[1]), Some(g)])]
        }),
        ("valid", |e, _| {
            vec![
                (0, [None, None, None, Some(e[2]), Some(e[2])]),
                (2, [Some(e[0]), None, None, Some(e[3]), Some(e[3])]),
                (3, [Some(e[2]), None, None, None, None]),
            ]
        }),
        ("empty", |_, _| vec![]),
        ("dead first on a later parent", |e, _| {
            vec![
                (0, [Some(e[1]), None, None, None, None]),
                (1, [None, None, None, BAD, Some(e[0])]),
            ]
        }),
        ("dead predecessor on the first child", |e, _| {
            vec![
                (0, [None, None, None, Some(e[1]), Some(e[1])]),
                (1, [Some(e[0]), BAD, None, None, None]),
            ]
        }),
        ("dead successor on the last child", |e, _| {
            vec![
                (0, [None, None, None, Some(e[1]), Some(e[1])]),
                (1, [Some(e[0]), None, BAD, None, None]),
            ]
        }),
        // Each end and sibling pair is locally consistent; only the
        // parent named by the first child, or the walk of the list, differs.
        ("first child of another parent", |e, _| {
            vec![
                (0, [None, None, None, Some(e[1]), Some(e[1])]),
                (1, [Some(e[2]), None, None, None, None]),
                (2, [None, None, None, Some(e[1]), Some(e[1])]),
            ]
        }),
        ("list stops before its last", |e, _| {
            vec![
                (0, [None, None, None, Some(e[1]), Some(e[3])]),
                (1, [Some(e[0]), None, Some(e[2]), None, None]),
                (2, [Some(e[0]), Some(e[1]), None, None, None]),
                (3, [Some(e[0]), None, None, None, None]),
            ]
        }),
    ];
    for (_, make) in BROKEN.iter().chain(extra) {
        let mut sim = empty(None).unwrap();
        let (all, gone) = sim.edit(|w| {
            let all: Vec<_> = (0..4).map(|i| w.spawn(Node(i))).collect();
            let gone = w.spawn(Node(9));
            w.despawn(gone);
            (all, gone)
        });
        let rows = make(&all, gone);
        sim.edit(|w| {
            for &(i, links) in &rows {
                w.forge_links(all[i], links);
            }
        });
        let (id, rule, dead) = match Sim::load::<Empty>(&sim.save()) {
            Ok(_) => (u64::MAX, 0, u64::MAX),
            Err(LoadError::Links { entity, rule }) => {
                let (n, d) = match rule {
                    LinkRule::Dead(e) => (1, word(Some(e))),
                    LinkRule::NotReciprocal => (2, u64::MAX),
                    LinkRule::NotAnEnd => (3, u64::MAX),
                    LinkRule::NotInItsParentsList => (4, u64::MAX),
                    LinkRule::Cycle => (5, u64::MAX),
                    _ => unreachable!(),
                };
                (word(Some(entity)), n, d)
            }
            Err(other) => panic!("{other}"),
        };
        print!("v {id} {rule} {dead}");
        for (i, links) in rows {
            print!(" {}", word(Some(all[i])));
            let mut mask = 0;
            for (j, link) in links.into_iter().enumerate() {
                print!(" {}", word(link));
                if link.is_some_and(|e| !sim.world().alive(e)) {
                    mask |= 1 << j;
                }
            }
            print!(" {mask}");
        }
        println!();
    }
}
