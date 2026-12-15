fn u(v: &V) -> u32 {
    v.as_u64().unwrap_or_default() as u32
}
fn rects(rows: &[ColumnRect]) -> V {
    V::Array(
        rows.iter()
            .map(|r| json!([r.column, r.x_px, r.width_px, r.visible]))
            .collect(),
    )
}
fn projection(t: &Table, q: &V) -> V {
    let g = ViewportGeometry::with_separating_hinge(
        u(&q["width"]),
        q["dual"] == true,
        q["separating"] == true,
        u(&q["x"]),
        u(&q["w"]),
    );
    let ox = u(&q["offset"]);
    let ow = u(&q["outlet"]);
    let rtl = q["rtl"] == true;
    if q["op"] == "rects" {
        let specs: Vec<_> = q["specs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().map(|i| i as u32))
            .collect();
        return rects(&compute_column_rects(ox, ow, &specs, g, rtl));
    }
    let r = state(q);
    let splits: Vec<_> = q["splits"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| SplitSpec {
            route: u(&s[0]) as usize,
            width: u(&s[1]),
            min_width: u(&s[2]),
        })
        .collect();
    let ps = presentation(&q["presentations"]);
    let rows = if q["op"] == "layout" {
        q["projected"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| ProjectedVisit {
                visit_id: item[0].as_u64().unwrap(),
                route: u(&item[1]),
                presented_stack: u(&item[2]),
                order: u(&item[3]),
                column: u(&item[4]) as u8,
                modal_group: item[5].as_u64(),
                presentation: presentation(&json!([item[6]]))[0],
                is_top: item[7] == true,
                inert: item[8] == true,
            })
            .collect()
    } else {
        project_stacks_for_viewport(t, &r, &ps, &splits, g)
    };
    if q["op"] == "project" && splits.is_empty() {
        assert_eq!(rows, project_stacks_for_width(t, &r, &ps, g.width_class()));
        if g.width_class() == WidthClass::Compact {
            assert_eq!(rows, project_stacks(t, &r, &ps));
        }
    }
    let visits: Vec<_> = rows
        .iter()
        .map(|r| {
            json!([
                r.visit_id,
                r.route,
                r.presented_stack,
                r.order,
                r.column,
                r.modal_group,
                r.presentation as u32,
                r.is_top,
                r.inert
            ])
        })
        .collect();
    if q["op"] == "layout" {
        assert_eq!(json!(visits), q["projected"]);
    }
    let layout = active_split_layout(&r, &rows, &splits, g, ox, ow, rtl, q["placeholder"] == true);
    json!([
        visits,
        rects(&layout.columns),
        layout.placeholder,
        layout.active_start,
        layout.active_end
    ])
}
