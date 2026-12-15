#[path = "table_input.rs"]
mod table_input;
use contract_syntax::RoutesDecl;
fn declaration(rows: Vec<RouteDecl>) -> RoutesDecl {
    RoutesDecl {
        slot: "nav".into(),
        fields: vec![],
        rows,
        redirects: vec![],
        span: Span::point(1, 1),
    }
}
fn table_cases() {
    for names in [
        vec![],
        vec!["/"],
        vec!["/a"],
        vec!["bad"],
        vec!["/", "/x"],
        vec!["/", "/x/:id"],
        vec!["/", "/x", "/x"],
        vec!["/", "/x/:id", "/x/a"],
        vec!["/", "/x/"],
        vec!["/", "/:id", "/:q"],
        vec!["/", "/a", "/a/b"],
        vec!["/", "/a/:id", "/a/:other/q"],
        vec!["/", "/bad//x"],
    ] {
        for mode in 0..=8 {
            let mut decl = declaration(
                names
                    .iter()
                    .enumerate()
                    .map(|(i, n)| {
                        let mut item = row(n);
                        item.name = format!("page{i}");
                        item.span = Span::point(i as u32 + 3, 1);
                        item
                    })
                    .collect(),
            );
            if decl.rows.len() > 1 {
                let r = &mut decl.rows[1];
                match mode {
                    1 => r.name = "page0".into(),
                    2 => r.parent = Some(9),
                    3 => r.parent = Some(0),
                    4 => r.tab = true,
                    5 => {
                        r.notfound = true;
                        r.pattern.clear();
                    }
                    6 => r.parent = Some(usize::MAX),
                    _ => (),
                }
            } else if mode != 0 {
                continue;
            }
            let mut t = routes::table(&decl);
            let mut result = vec![];
            for (i, item) in t.routes.iter().enumerate() {
                assert_eq!(
                    (&item.name, &item.pattern),
                    (&decl.rows[i].name, &decl.rows[i].pattern)
                );
                assert!(item.allowed_values.is_none());
                result.extend((i as u32).to_le_bytes());
                result.extend((item.parent.unwrap_or_default() as u64).to_le_bytes());
                result.extend([
                    item.parent.is_some() as u8,
                    item.tab as u8,
                    item.notfound as u8,
                    0,
                ]);
            }
            record(
                "table",
                &table_input::projection(&decl),
                "",
                "",
                "",
                "",
                0,
                &result,
            );
            match mode {
                7 => t.routes[1].allowed_values = Some(vec![]),
                8 => t.routes[1].allowed_values = Some(vec!["a".into(), "b".into()]),
                _ => (),
            }
            for sites in [decl.rows.len(), 0] {
                let mut src = decl.clone();
                src.rows.truncate(sites);
                let (p, pool) = table_input::loan(&t, 0, sites);
                let mut msg = vec![];
                let id = match routes::check_table(&src, &t) {
                    Ok(()) => 0,
                    Err(e) => {
                        let slot = src
                            .rows
                            .iter()
                            .position(|r| r.span == e.span)
                            .map_or(u32::MAX, |i| i as u32);
                        msg.extend(slot.to_le_bytes());
                        msg.extend(e.message.as_bytes());
                        match e.id {
                            "route-duplicate" => 1,
                            "route-shadowed" => 2,
                            "route-parent-param" => 3,
                            "route-root" => 4,
                            "route-pattern" => 5,
                            _ => unreachable!(),
                        }
                    }
                };
                record("check_table", &p, &pool, "", "", "", id, &msg);
            }
            if mode == 0 || mode == 5 || mode >= 7 {
                let (p, pool) = table_input::loan(&t, 1, 0);
                for url in [
                    "/", "/a", "/x/", "/x/a?q=z", "/x/b", "/x/c", "/a/../a", "/no",
                ] {
                    record(
                        "check_table",
                        &p,
                        &pool,
                        url,
                        "",
                        "",
                        t.matches_pattern(url).is_some() as u32,
                        b"",
                    );
                }
            }
        }
    }
}
