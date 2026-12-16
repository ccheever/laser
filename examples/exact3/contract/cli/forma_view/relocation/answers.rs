// Keep the real Rust signatures in the probe. The controls also cover
// the surrounding conversion in each public answer adapter.
fn answer_probes() {
    let folding = exact_forma::check(
        "forma t\n\nicons\n  icon.a = icon(sf \"star\")\n",
        &contract_lower::forma_vocab(),
    )
    .unwrap();
    let axes =
        exact_forma::parse("forma t\naxes\n  zoom = a | b | c\n  density = regular | compact\n")
            .unwrap()
            .axes;
    let app = index_fixture();
    let d = exact_forma::Diagnostic {
        id: "forma",
        line: 536870912,
        col: 3,
        message: "param.abc line 268435461".into(),
    };
    let file = "file.forma";
    let name = "icon.a";
    probe::check(0, &answers::temp_name("forma-a.tmp"), || {
        adapted::temp_name("forma-a.tmp")
    });
    probe::check(1, &answers::no_token(&folding, name), || {
        adapted::no_token(&folding, name)
    });
    probe::check(2, &answers::diagnostic(file, &d), || {
        adapted::diagnostic(file, &d)
    });
    probe::check(31, &answers::located(file, &d, &app), || {
        adapted::located(file, &d, &app)
    });
    probe::check(3, &answers::refused(file, vec![d.clone()]), || {
        adapted::refused(file, vec![d.clone()])
    });
    probe::check(4, &answers::modes_of(&axes, 4), || {
        adapted::modes_of(&axes, 4)
    });
}
fn generate_answers(limit: usize) {
    let mut seed = 1167u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    let folding = exact_forma::check(
        "forma t\n\nicons\n  icon.a = icon(sf \"star\")\n",
        &contract_lower::forma_vocab(),
    )
    .unwrap();
    let mut axes =
        exact_forma::parse("forma t\naxes\n  zoom = a | b | c\n  density = regular | compact\n")
            .unwrap()
            .axes;
    for i in 0..limit {
        let byte = (i % 256) as u8;
        let key = format!("{}{}\t\"\\", char::from(byte), next());
        let file = format!("{}.forma", next());
        let name = if i % 3 == 0 { "icon.a" } else { &key };
        assert_eq!(
            adapted::no_token(&folding, name),
            answers::no_token(&folding, name)
        );
        let d = exact_forma::Diagnostic {
            id: "forma",
            line: next() as u32,
            col: next() as u32,
            message: key.clone(),
        };
        assert_eq!(
            adapted::diagnostic(&file, &d),
            answers::diagnostic(&file, &d)
        );
        let ds = vec![d; next() % 4];
        assert_eq!(
            adapted::refused(&file, ds.clone()),
            answers::refused(&file, ds)
        );
        axes[0].name.value = if i % 3 == 0 {
            axes[1].name.value.clone()
        } else {
            key.clone()
        };
        axes[1].values[0] = key;
        let tuple = next();
        let a = &axes[..next() % 3];
        assert_eq!(adapted::modes_of(a, tuple), answers::modes_of(a, tuple));
        let mut name = b"forma-a.tmp".to_vec();
        name[next() % 11] = byte;
        let expected = std::str::from_utf8(&name).is_ok_and(answers::temp_name);
        assert_eq!(fv_bindings::cli_fv_temp_name(&name).unwrap(), expected);
    }
    println!(
        "{}",
        json!({"accepted":limit,"seed":1167,"entries":["temp_name","no_token","diagnostic","refused","modes_of"]})
    );
}
