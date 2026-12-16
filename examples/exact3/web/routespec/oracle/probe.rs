#[test]
fn routespec_boundaries() {
    let mut raw = contract::compile(
        "routes nav\n  home \"/\"\ncomponent App\n  view\n    text top(nav).url\n",
    )
    .unwrap();
    let mut seed = 1212u32;
    let mut bodies = vec![
        vec![],
        vec![255],
        vec![33],
        vec![33, 255],
        vec![33, 19],
        vec![33, 61],
        vec![33, 16, 12, 5, 0],
        vec![33, 16, 30, 12, 0, 0, 0, 33, 16, 29, 13, 0, 0, 0, 12, 2, 0],
        vec![31, 8, 0, 0, 0, 33, 19, 40, 33, 61, 40],
        vec![49, 10, 0, 0, 0, 38, 0, 0, 33, 61, 40],
        vec![33, 16, 12, 2, 0],
        vec![33, 16, 5, 32, 12, 5, 0],
        vec![33, 16, 37, 38, 0, 0, 39, 12, 2, 0],
        vec![29, 5, 0, 0, 0, 33, 61],
        vec![30, 7, 0, 0, 0, 33, 19, 33, 61],
        vec![48, 7, 0, 0, 0, 33, 61, 40],
    ];
    bodies.extend([
        vec![48, 0, 0, 0, 0],
        vec![1, 1, 49, 0, 0, 0, 0, 33, 19],
        vec![1, 1, 48, 0, 0, 0, 0, 33, 61],
        vec![1, 1, 49, 2, 0, 0, 0, 33, 61],
    ]);
    for field in [2, 5] {
        let mut pairs = vec![33, 16];
        pairs.extend([0; 18]);
        pairs.extend([46, 1, 0, 0, 0, 36, 12, field, 0]);
        bodies.push(pairs);
        bodies.push(vec![
            33, 16, 1, 1, 30, 13, 0, 0, 0, 1, 0, 33, 16, 12, field, 0,
        ]);
        bodies.push(vec![33, 16, 1, 1, 35, 0, 0, 0, 0, 1, 0, 12, field, 0]);
        bodies.push(vec![
            33, 16, 1, 1, 41, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 12, field, 0,
        ]);
    }
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        bodies.push(vec![
            33,
            (seed % 63) as u8,
            12,
            (seed >> 16) as u8 % 7,
            0,
            40,
        ])
    }
    for body in bodies {
        let code = Code {
            offset: raw.code.len() as u32,
            len: body.len() as u32,
        };
        raw.code.to_mut().extend(body);
        let plan = Plan::new(&raw);
        for snapshot in [false, true] {
            let _ = reads(&plan, code, snapshot);
        }
    }
}

#[test]
fn routespec_links() {
    let raw = contract::compile(
        r#"routes nav
  home "/"
  item "/items/:id"
component App
  derive current = top(nav).url
  view
    column
      link href=current
        text "Current"
      link href=top(nav).fragment
        text "Fragment"
      link href="/"
        text "Plain"
"#,
    )
    .unwrap();
    let plan = Plan::new(&raw);
    let links = shared_hrefs(&plan);
    assert_eq!(links.len(), 2);
    assert!(needed(&plan));
}

#[test]
fn routespec_href_decode() {
    let mut raw = contract::compile(
        "routes nav\n  home \"/\"\ncomponent App\n  view\n    text top(nav).url\n",
    )
    .unwrap();
    for body in [
        vec![255],
        vec![33],
        vec![33, 61, 255],
        vec![33, 19, 33],
        vec![1, 1, 255],
    ] {
        let code = Code {
            offset: raw.code.len() as u32,
            len: body.len() as u32,
        };
        raw.code.to_mut().extend(body);
        let plan = Plan::new(&raw);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            original_inputs::link(&plan, code)
        }));
        let mut packet = inputs(&plan, Some((Code::default(), None)), true);
        packet.0.truncate(packet.0.len() - 28);
        packet.row(40, 1, 2, 0, "", "", plan.code(code));
        save(17, packet, [result.map_or(2, |v| v as u8)]);
    }
}
