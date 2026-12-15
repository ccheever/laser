fn main() {
    SKIP.set(String::new()).unwrap();
    let mut r = Stream(0x2860_2026_1215_1ace);
    let names = [
        "",
        "a",
        "b",
        "a#foo",
        "a#",
        "a#foo.",
        "foo",
        "foo.",
        "#",
        "#.",
        ".x",
        "a#C.x",
        "C.x",
        "a#C",
        "b#C",
        "b#C.x",
        "é#C.x",
        "a.b#C.x",
        "#C",
        "#C.x",
        "a#C..",
        "C..",
        "a#C.#.x",
        "a#b#foo",
        "a#b#C.x",
        "a#C.é",
        "a#x.y.z",
        ".",
        "..",
        "a#.",
        "z#🦀.é",
    ];
    let values = [
        "",
        "p",
        "pa",
        "par",
        "param",
        "param.",
        "param.fo",
        "param.foo",
        "param.é",
        "a#foo",
        "C.x",
    ];
    for _ in 0..20000 {
        let ps: Vec<_> = (0..r.next() % 9)
            .map(|i| {
                let mut p = token("a#C", &format!("p{i}"));
                p.full = r.pick(&names).into();
                p.token = r.pick(&values).into();
                p
            })
            .collect();
        let ids: Vec<String> = (0..r.next() % 4)
            .map(|_| r.pick(&names).to_string())
            .collect();
        let got = names::Resolver::new(&ps, &ids);
        let want = params::Resolver::new(&ps, &ids);
        for q in names.iter().chain(values.iter()) {
            let outcome = |r: Result<&params::ParamToken, LowerError>| {
                r.map(|p| p.param.name.clone())
                    .map_err(|e| (e.id, e.message))
            };
            let items = || ps.iter().map(|p| (&p.full, &p.token)).collect::<Vec<_>>();
            assert_eq!(
                outcome(got.resolve(q)),
                outcome(want.resolve(q)),
                "{:?} {ids:?} {q:?}",
                items()
            );
            assert_eq!(
                got.names_a_param(q),
                want.names_a_param(q),
                "{:?} {ids:?} {q:?}",
                items()
            );
        }
        if ps.iter().all(|p| !p.token.is_empty()) {
            let msg = "éparam.éparam.foo param.🦀.param.";
            let expected = params::shown(msg, &ps);
            assert_eq!(names::shown(msg, &ps), expected);
            assert_eq!(names::Shown::new(&ps).text(msg), expected);
        }
    }
    println!("20000 sets x {} queries passed", names.len() + values.len());
}
