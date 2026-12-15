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
