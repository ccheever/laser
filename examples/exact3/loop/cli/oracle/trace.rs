struct TraceUnit {
    id: String,
    prepare: Option<String>,
    check: String,
    source: Option<String>,
    blocking: bool,
}
impl TraceUnit {
    fn gate(&self) -> bool {
        self.blocking
    }
}
struct Catalog {
    units: Vec<TraceUnit>,
}

fn samples() {
    let catalog = Catalog {
        units: [
            ("first", None, "go", Some("z"), false),
            ("second", None, "go", Some("a"), true),
            ("other", Some(""), "go", Some("a"), true),
            ("default:g", None, "go", None, true),
            ("default:x", None, "x", None, false),
            ("last", None, "run", Some("m"), false),
            ("α", None, "go", Some("z"), true),
        ]
        .into_iter()
        .map(|(id, p, c, f, g)| TraceUnit {
            id: id.into(),
            prepare: p.map(String::from),
            check: c.into(),
            source: f.map(String::from),
            blocking: g,
        })
        .collect(),
    };
    let mut data = vec![];
    for (ids, check, fail) in [
        ("", false, false),
        ("missing", true, false),
        ("default:g", false, false),
        ("default:g", true, false),
        ("first", false, false),
        ("first second first other last", false, false),
        ("last first", false, true),
        ("default:x", true, false),
        ("last other", true, false),
        ("last", false, false),
        ("first default:g", false, false),
        ("other missing", false, false),
        ("α", false, false),
        ("other first last", false, false),
        ("first first", true, true),
    ] {
        let ids: Vec<String> = ids.split_whitespace().map(String::from).collect();
        let mut actions = vec![];
        let error = sample_trace(&catalog, &ids, check, fail, &mut actions).err();
        data.push(json!([ids, check, fail, actions, error]));
    }
    let rows = catalog
        .units
        .iter()
        .map(|u| json!([u.id, u.prepare, u.check, u.source, u.blocking]))
        .collect::<Vec<_>>();
    println!("{}", json!([rows, data]));
}
