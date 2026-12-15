include!("broken.rs");

fn validation() {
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
