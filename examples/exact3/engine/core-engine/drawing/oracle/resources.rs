fn resource_cases() {
    let source = r#"type Reading = {
  value: number,
}
component App
  state k = 1
  resource a = readData(k) as shape Reading else empty()
  resource b = readData(k) as shape Reading else empty()
  resource c = readData(k) as shape Reading else empty()
  view
    column
      canvas surface=chart(a.value, b.value, c.value) width=120 height=80
      canvas surface=chart(a.value, b.value, k) width=120 height=80
      canvas surface=other(c.value) width=120 height=80
"#;
    let plan = contract::compile(source).unwrap();
    let mut owner = draw_resources::Resources::new(&plan, &["chart"]);
    for (op, t) in [
        (0, 0),
        (1, 0),
        (3, 3),
        (2, 9),
        (1, 8),
        (0, 0),
        (0, 8),
        (0, 9),
        (0, 9),
        (1, 10),
        (2, 10),
        (0, 10),
        (1, u64::MAX),
        (0, u64::MAX),
    ] {
        if op == 0 {
            owner.settled(t);
        } else {
            owner.issued(t, ["", "a", "b", "c"][op]);
        }
        let (stamp, block) = owner.status("chart");
        let index = match block {
            None => 0,
            Some("a") => 1,
            Some("b") => 2,
            _ => panic!(),
        };
        let ready = std::mem::take(&mut owner.ready);
        let mask = u32::from(ready.contains("a")) + 2 * u32::from(ready.contains("b"));
        assert_eq!(owner.status("other"), (0, None));
        println!("resource {op} {t} {stamp} {index} {mask}");
    }
}

fn probes() {
    let plan = fixture();
    let mut resource = draw_resources::Resources::new(&plan, &["chart"]);
    resource.issued(1, "r");
    for again in [false, true] {
        for bypass in [false, true] {
            resource.seed_resource_reads = again;
            resource.seed_bypass = bypass;
            let (stamp, block) = resource.status("chart");
            println!(
                "probe {again} {bypass} {stamp} {} {}",
                u32::from(block.is_some()),
                resource.reads.get()
            );
        }
    }
}
