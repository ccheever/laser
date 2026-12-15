#[test]
fn harvest_paths() {
    for resource in [false, true] {
        for variant in [false, true] {
            let a = Nested {
                maybe: Some(Inner { hp: 1 }),
                choice: Choice::Named { hp: 1 },
            };
            let mut b = a;
            if variant {
                b.choice = Choice::Named { hp: 2 };
            } else {
                b.maybe.as_mut().unwrap().hp = 2;
            }
            if resource {
                crate::path(
                    &ResourceNested::shape(),
                    &encode(&ResourceNested(a)),
                    &encode(&ResourceNested(b)),
                );
            } else {
                crate::path(&Nested::shape(), &encode(&a), &encode(&b));
            }
        }
    }
    crate::path(
        &Choice::shape(),
        &encode(&Choice::Empty),
        &encode(&Choice::Named { hp: 1 }),
    );
}

fn harvest_metadata<G: Game>(mode: u8) {
    let reg = G::registration();
    let r = &reg.lists()[1].resources[0];
    let mut default = data::Writer::new();
    let mut unit = "";
    let mut outer = u32::MAX;
    let mut inner = u32::MAX;
    let mut declared = "";
    if let data::About::Record(name, told) = (r.about)() {
        declared = name;
        if let Some(put) = told.fields[0].default {
            put(&mut default);
        }
        unit = told.fields[0].unit;
        if let data::About::Capped(n, item) = (told.fields[1].about)() {
            outer = n;
            if let data::About::Capped(n, _) = item() {
                inner = n;
            }
        }
    }
    let d = authoring::describe::<G, ()>().unwrap();
    let c = d.columns.iter().find(|c| c.id == r.id).unwrap();
    let Node::Record(_, names, _, fields) = &d.nodes[c.node.unwrap() as usize] else {
        panic!()
    };
    let Node::Seq { item, cap } = &d.nodes[fields[1].node as usize] else {
        panic!()
    };
    let Node::Str(limit) = &d.nodes[*item as usize] else {
        panic!()
    };
    let h = crate::hex;
    crate::record(format!(
        "metadata {mode} {} {} {} {} {} {outer} {inner} {} {} {} {} {} {} {} {}",
        h(r.name.as_bytes()),
        h(r.short.as_bytes()),
        h(declared.as_bytes()),
        h(unit.as_bytes()),
        h(default.as_bytes()),
        c.sort == Sort::Content,
        h(c.short.as_bytes()),
        h(names[0].as_bytes()),
        h(fields[0].unit.as_bytes()),
        h(&fields[0].default),
        fields[0].defaulted,
        cap.unwrap_or(u32::MAX),
        limit.unwrap_or(u32::MAX)
    ));
}
#[test]
fn harvest_declarations() {
    macro_rules! capture {
        ($mode:literal,$fault:literal) => {{
            harvest_metadata::<small::Scene<$mode, $fault>>($mode);
            harvest_metadata::<large::Scene<$mode, $fault>>($mode);
        }};
    }
    capture!(0, false);
    capture!(1, false);
    capture!(2, false);
    capture!(0, true);
    capture!(1, true);
    capture!(2, true);
}

mod projection {
    use exact_game_core::authoring::{Description, Node};
    mod transport {
        include!(concat!(
            env!("SCHEMA_DIR"),
            "/../content/oracle/adapter/description.rs"
        ));
    }
    pub(super) fn record(d: &Description) {
        let p = transport::Projection::from_description(d);
        let table = |words: &[u64]| {
            crate::hex(
                &words
                    .iter()
                    .flat_map(|x| x.to_le_bytes())
                    .collect::<Vec<_>>(),
            )
        };
        crate::record(format!(
            "author {} {} {} {} {} {} {} {} {} {} {} {} {}",
            d.format,
            d.hz,
            d.chance,
            table(&p.lists),
            table(&p.columns),
            table(&p.tools),
            table(&p.nodes),
            table(&p.members),
            table(&p.names),
            table(&p.assets),
            crate::hex(&p.text),
            d.digest(),
            crate::hex(&encode_description(d))
        ));
    }
    fn encode_description(d: &Description) -> Vec<u8> {
        exact_game_core::data::encode(d)
    }
}

pub(crate) fn authors() {
    fn pair<const MODE: u8, const DROP: bool>() {
        let d = authoring::describe::<small::Scene<MODE, DROP>, ()>().unwrap();
        let mut other = authoring::describe::<large::Scene<MODE, DROP>, ()>().unwrap();
        other.lists.clone_from(&d.lists);
        projection::record(&d);
        projection::record(&other);
        assert_eq!(d.digest() == other.digest(), DROP);
    }
    pair::<0, false>();
    pair::<1, false>();
    pair::<2, false>();
    pair::<0, true>();
    pair::<1, true>();
    pair::<2, true>();
}
