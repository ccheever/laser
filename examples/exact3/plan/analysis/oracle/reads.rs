use super::*;
use a::viewport::*;
use a::viewport_reads::*;
use exact_plan::*;
use scans::*;
include!("adapter/read_wire.rs");
fn snapshot(r: &Reads) -> Vec<u8> {
    let mut b = vec![0; FIELDS.len()];
    for (i, k) in FIELDS.iter().enumerate() {
        if let Some(items) = r.comparisons_for(k) {
            for item in items {
                b[i] = 1;
                pair(&mut b, k, item.op, &item.constant)
            }
        } else {
            b[i] = 2
        }
    }
    b
}
fn media(rows: Option<Vec<Media>>) -> Vec<u8> {
    let Some(rows) = rows else { return vec![0] };
    let mut b = vec![1];
    for item in rows {
        pair(&mut b, item.fact, item.op, &item.constant);
        put(&mut b, &item.query)
    }
    b
}
fn project(f: &mut Cases, r: &Reads) {
    let b = snapshot(r);
    let req = |s: &str| request(&b, s.as_bytes());
    f.case(0, req(""), [r.any() as u8]);
    f.case(5, req(""), media(r.media()));
    for k in FIELDS.iter().copied().chain(["?"]) {
        if !r.reads(k) && k != "?" {
            continue;
        }
        f.case(1, req(k), [r.reads(k) as u8]);
        f.case(4, req(k), media(r.media_for(k)));
        let mut d = vec![];
        if let Some(items) = r.comparisons_for(k) {
            d.push(1);
            for item in items {
                pair(&mut d, item.fact, item.op, &item.constant)
            }
        } else {
            d.push(0)
        }
        f.case(3, req(k), d)
    }
    for v in [
        Viewport::default(),
        Viewport {
            width: 640.,
            preferences: Preferences::from_bits(33),
            device_pixel_ratio: Some(2.),
            ..Viewport::default()
        },
    ] {
        let a = facts::view(v);
        f.case(2, request(&b, &a), r.key(&v));
        for k in FIELDS {
            for item in r.comparisons_for(k).unwrap_or_default() {
                let mut s = a.clone();
                pair(&mut s, k, item.op, &item.constant);
                f.case(6, s, [item.holds(&v) as u8]);
            }
        }
    }
}
pub fn harvest() {
    let mut f = Cases::new("reads");
    let mut g = Cases::new("project");
    let empty = Reads::default();
    f.case(2, [], []);
    g.case(0, request(&[], &[]), [empty.any() as u8]);
    g.case(1, request(&[], b"?"), [empty.reads("?") as u8]);
    g.case(
        2,
        request(&[], &facts::view(Viewport::default())),
        empty.key(&Viewport::default()),
    );
    g.case(5, request(&[], &[]), media(empty.media()));
    let mut p = values::sample();
    p.resources[0].source = StrId(6);
    p.fields.clear();
    for k in FIELDS {
        let id = p.strings.iter().len();
        p.strings.push(*k);
        p.fields.push(FieldsRow {
            name: StrId(u32::try_from(id).unwrap()),
            ty: TypesId(0),
        })
    }
    p.types[6].fields.len = u32::try_from(FIELDS.len()).unwrap();
    let field = |id: u8| vec![8, 0, 0, 0, 0, 12, id, 0];
    let num = |n: f64| [vec![0], n.to_le_bytes().to_vec()].concat();
    let mut bodies = vec![
        vec![],
        vec![8, 0, 0, 0, 0, 40],
        vec![40],
        [num(1.), field(23), vec![23, 40]].concat(),
        [field(9), num(0.), vec![21, 40]].concat(),
        [field(0), vec![40, 29, 0, 0, 0, 0]].concat(),
        [field(0), vec![40, 49, 0, 0, 0, 0]].concat(),
        [vec![8, 1, 0, 0, 0, 40], field(0)].concat(),
        field(22),
        [field(0), vec![255]].concat(),
        [field(0), vec![37, 38, 0, 0], num(640.), vec![26, 39, 40]].concat(),
        [field(0), vec![29, 13, 0, 0, 0], num(1.), vec![25, 40]].concat(),
        [field(0), field(1), vec![21, 40]].concat(),
        [field(13), vec![2, 1, 0, 0, 0, 21, 40]].concat(),
    ];
    for op in 21..=26 {
        bodies.push(
            [
                num(320.),
                field(1),
                vec![op],
                field(0),
                num(640.),
                vec![op],
                field(0),
                num(640.),
                vec![op, 40],
            ]
            .concat(),
        );
    }
    for (i, k) in [
        (19, "coarse"),
        (20, "hover"),
        (15, "fullscreen"),
        (11, "more"),
        (12, "dark"),
        (12, "light"),
        (19, "bad"),
    ] {
        let id = u8::try_from(p.strings.iter().len()).unwrap();
        p.strings.push(k);
        bodies.push([field(i), vec![2, id, 0, 0, 0, 22, 40]].concat())
    }
    for i in [9, 10] {
        bodies.push([field(i), vec![1, 0, 21, 40]].concat())
    }
    for seed in random().take(6) {
        bodies.push([field(0), num(f64::from(seed) / 7.), vec![23, 40]].concat())
    }
    for b in bodies {
        p.code = Default::default();
        let body = code(&mut p, &b);
        let r = Reads::of_codes(&p, &[body], &[]);
        f.case(1, wire::selected(&p, 0, &[body], &[]), snapshot(&r));
        project(&mut g, &r)
    }
    p.code = Default::default();
    p.resources[0].source = StrId(0);
    f.case(0, all(&p), snapshot(&Reads::of(&p)));
    p.resources[0].source = StrId(6);
    let ret = code(&mut p, &[field(0), vec![40]].concat());
    let arg = code(&mut p, &[7, 0, 0, 0, 0, 40]);
    p.derives.push(derive(ret, false));
    p.args[0].expr = arg;
    let act = code(&mut p, &[vec![9, 0, 0], num(500.), vec![25, 40]].concat());
    p.actions.push(action(act));
    p.handlers.push(HandlersRow {
        action: ActionsId(0),
        event: EventKind::Press,
        args: ArgsRange { start: 0, len: 1 },
    });
    let r = Reads::of(&p);
    f.case(0, all(&p), snapshot(&r));
    project(&mut g, &r);
    p.derives.push(derive(arg, false));
    p.args[0].expr = code(&mut p, &[7, 1, 0, 0, 0, 40]);
    let chained = Reads::of(&p);
    f.case(0, all(&p), snapshot(&chained));
    p.args[0].expr = arg;
    for entries in [vec![act], vec![arg], vec![arg, act], vec![arg, act, arg]] {
        let h = [HandlersId(0)];
        let r = Reads::of_codes(&p, &entries, &h);
        f.case(1, wire::selected(&p, 0, &entries, &h), snapshot(&r));
        project(&mut g, &r)
    }
}
