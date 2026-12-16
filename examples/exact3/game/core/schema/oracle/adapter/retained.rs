mod schema_projection {
    use super::*;
    use data::Shape;
    include!(concat!(env!("SCHEMA_DIR"), "/oracle/adapter/labels.rs"));
    #[allow(dead_code, unused_imports)]
    mod gc {
        include!(env!("SCHEMA_ABI"));
    }

    fn retained<const PAGED: bool>(resource: bool, variant: bool, control: &str) {
        let mut sim = Sim::new::<Shapes<PAGED>>((), 1, Identity::default()).unwrap();
        let pin = sim.checkpoint();
        let checkpoint = pin.open();
        let before = sim.save();
        let mut pair = None;
        sim.edit(|world| {
            let mut change = |v: &mut Nested| {
                let old = *v;
                if variant {
                    v.choice = Choice::Named { hp: 2 };
                } else {
                    v.maybe.as_mut().unwrap().hp = 2;
                }
                pair = Some((old, *v));
            };
            if resource {
                change(&mut world.resource_mut::<ResourceNested>().0);
            } else {
                world
                    .query::<&mut Nested>()
                    .for_each(|mut v| change(&mut v));
            }
        });
        let saved = first_difference(&before, &sim.save()).unwrap().unwrap();
        assert_eq!(checkpoint.first_difference(&sim).unwrap().unwrap(), saved);
        let (old, new) = pair.unwrap();
        let (shape, a, b) = if resource {
            (
                ResourceNested::shape(),
                encode(&ResourceNested(old)),
                encode(&ResourceNested(new)),
            )
        } else {
            (Nested::shape(), encode(&old), encode(&new))
        };
        let (a, b) = if resource {
            let mut restored = vec![0; a.len()];
            let mut displaced = vec![0; b.len()];
            let mut r = gc::GcSchemaCapture::default();
            let fault = std::env::var("CAPTURE_CONTROL").unwrap_or_default();
            if fault != "skip" {
                r = gc::gc_schema_capture(
                    Shapes::<PAGED>::registration().lists()[1].id.0,
                    ResourceNested::ID, 42, false, false, 0,
                    &a, &b, &mut restored, &mut displaced,
                ).unwrap();
                if fault == "alter" || fault == "discard" {
                    restored[0] ^= 1;
                    eprintln!("altered capture");
                }
            }
            if fault == "discard" {
                restored.copy_from_slice(&a);
                displaced.copy_from_slice(&b);
            }
            assert!(r.ok && !r.hashed && r.revision == 42);
            assert_eq!(displaced, b);
            sim.restore(&pin).unwrap();
            let actual = sim.edit(|world| encode(&*world.resource::<ResourceNested>()));
            assert_eq!(restored, actual);
            eprintln!("verified capture");
            (restored, displaced)
        } else {
            (a, b)
        };
        let mut path = Vec::new();
        shape
            .first_difference(
                &mut data::Reader::new(&a),
                &mut data::Reader::new(&b),
                &mut path,
            )
            .unwrap()
            .unwrap();
        let expected = shape.path_names(&path);
        let mut names = data::Writer::new();
        labels(&shape, "", &mut names);
        let mut writer = data::Writer::new();
        shape.encode(&mut writer);
        let wire = writer.into_bytes();
        let mut dst = [0; 128];
        let mut n = 0;
        if control != "skip" {
            n = gc::gc_schema_retained(
                &wire,
                names.as_bytes(),
                &[&a[..], &b[..]].concat(),
                a.len() as u32,
                &mut vec![0; 12 + 8 * wire.len()],
                &mut vec![0; names.as_bytes().len()],
                &mut dst,
            )
            .unwrap();
            if control == "alter" || control == "discard" {
                n = 0;
                eprintln!("altered path");
            }
        }
        let got = if control == "discard" {
            shape.path_names(&path)
        } else {
            std::str::from_utf8(&dst[..n as usize]).unwrap().to_string()
        };
        assert_eq!(got, expected);
        assert!(saved
            .describe(&Shapes::<PAGED>::registration())
            .contains(&got));
    }

    #[test]
    fn retained_paths() {
        let control = std::env::var("PROJECTION_CONTROL").unwrap_or_default();
        for resource in [false, true] {
            for variant in [false, true] {
                retained::<false>(resource, variant, &control);
                retained::<true>(resource, variant, &control);
            }
        }
    }

    fn capacities<G: Game>(control: &str) {
        let entry = &G::registration().lists()[1].resources[0];
        let about = (entry.about)();
        let mut queue = vec![about];
        let (mut kinds, mut limits, mut children, mut counts) = (vec![], vec![], vec![], vec![]);
        while kinds.len() < queue.len() {
            let item = queue[kinds.len()];
            let start = queue.len();
            use data::About::*;
            let (kind, cap) = match item {
                Plain => (0, 0),
                Hint(f, _) => {
                    queue.push(f());
                    (1, 0)
                }
                Capped(n, f) => {
                    queue.push(f());
                    (2, n)
                }
                Items(f) => {
                    queue.push(f());
                    (3, 0)
                }
                Record(_, fields) => {
                    queue.extend(fields.fields.iter().map(|f| (f.about)()));
                    (4, 0)
                }
                Enum(..) => (5, 0),
            };
            kinds.push(kind);
            limits.push(cap);
            children.push(start as u32);
            counts.push((queue.len() - start) as u32);
        }
        let d = authoring::describe::<G, ()>().unwrap();
        let c = d.columns.iter().find(|c| c.id == entry.id).unwrap();
        let Node::Record(_, _, _, fields) = &d.nodes[c.node.unwrap() as usize] else {
            panic!()
        };
        let Node::Seq { item, cap } = d.nodes[fields[1].node as usize] else {
            panic!()
        };
        let Node::Str(inner) = d.nodes[item as usize] else {
            panic!()
        };
        let expected: Vec<_> = [cap, inner].into_iter().flatten().collect();
        let mut dst = [0; 2];
        let mut n = 0;
        if control != "skip" {
            n = gc::gc_schema_caps(&kinds, &limits, &children, &counts, 1, &mut dst).unwrap();
            if control == "alter" || control == "discard" {
                n = 0;
                eprintln!("altered capacities");
            }
        }
        let got = if control == "discard" {
            expected.clone()
        } else {
            dst[..n as usize].to_vec()
        };
        assert_eq!(got, expected);
    }

    #[test]
    fn nested_capacities() {
        let c = std::env::var("PROJECTION_CONTROL").unwrap_or_default();
        macro_rules! run {
            ($mode:literal) => {{
                capacities::<small::Scene<$mode>>(&c);
                capacities::<large::Scene<$mode>>(&c);
                capacities::<small::Scene<$mode, true>>(&c);
                capacities::<large::Scene<$mode, true>>(&c);
            }};
        }
        run!(0);
        run!(1);
        run!(2);
    }
}
