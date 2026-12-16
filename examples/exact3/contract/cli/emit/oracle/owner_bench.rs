// The private symbols path prints a tagged record with aliased children.
// Compare the record and discovery order with the borrowed alias map
// and with a fresh alias map, including lookup and conversion costs.
fn owner_cost() {
    use contract_types::{Shapes, Ty};
    let mut shapes = Shapes::default();
    shapes.map.insert("class".into(), vec![]);
    shapes.map.insert("wire-result".into(), vec![]);
    shapes.tagged_enums.insert(
        "wire-result".into(),
        vec![
            (
                "ok".into(),
                vec![("record".into(), Ty::Record("class".into()))],
            ),
            (
                "error".into(),
                vec![(
                    "messages".into(),
                    Ty::List(Box::new(Ty::Option(Box::new(Ty::String)))),
                )],
            ),
        ],
    );
    let ty = Ty::TaggedEnum("wire-result".into());
    let names = original_owner::aliases(&shapes, true);
    assert_eq!(names, typescript::aliases(&shapes, true));
    let want = original_owner::render(&shapes, &names, &ty);
    assert_eq!(want.1, vec![Ty::Record("class".into())]);
    let stock = || {
        let s = black_box(&shapes);
        assert_eq!(
            original_owner::render(s, &original_owner::aliases(s, true), black_box(&ty)),
            want
        );
    };
    let full = || {
        let s = black_box(&shapes);
        assert_eq!(
            typescript::render(s, &typescript::aliases(s, true), black_box(&ty)),
            want
        );
    };
    let rust = || {
        assert_eq!(
            original_owner::render(black_box(&shapes), black_box(&names), black_box(&ty)),
            want
        )
    };
    let k = || {
        assert_eq!(
            typescript::render(black_box(&shapes), black_box(&names), black_box(&ty)),
            want
        )
    };
    stock();
    full();
    rust();
    k();
    println!(
        "pair,rust_ns,k_integrated_ns,rust_repeat_ns,k_section_ns,rust_section_ns,fields,output_bytes"
    );
    for i in 0..15 {
        let (r, k, rs, ks) = if i % 2 == 0 {
            (elapsed(stock), elapsed(full), elapsed(rust), elapsed(k))
        } else {
            let t = elapsed(full);
            let r = elapsed(stock);
            let ks = elapsed(k);
            (r, t, elapsed(rust), ks)
        };
        println!(
            "{i},{r},{k},{},{ks},{rs},3,{}",
            elapsed(stock),
            want.0.len()
        );
    }
}
