fn stylesheet(plan: &Plan) -> String {
    use crate::windows_k as k;
    let included = |n: &exact_plan::NodesRow| crate::regions::included(plan, n.parent, n.arm);
    let mut styles = 0;
    for n in plan.nodes.iter().filter(included) {
        for binding in n
            .bindings
            .iter()
            .map(|i| plan.binding(i))
            .filter(|b| is_prop(b, PropId::ListStyle))
        {
            styles |= match crate::routes::split::literal_value(plan, binding.expr).unwrap() {
                "grouped" => 1,
                "inset-grouped" => 2,
                "plain" => 4,
                style => panic!("unexpected compiler style {style}"),
            };
        }
    }
    let cards = cards(plan);
    let symbols = leading_rows(plan);
    let mut words = Vec::new();
    let mut data = Vec::new();
    let mut has_top = false;
    let mut direction = false;
    let mut add = |site: usize, kind: u32, value: String| {
        words.extend([site as u32, kind, data.len() as u32, value.len() as u32]);
        data.extend_from_slice(value.as_bytes());
    };
    for (site, n) in plan.nodes.iter().enumerate().filter(|(_, n)| included(n)) {
        has_top |=
            parent(plan, n.parent, n.arm).is_some_and(|p| cards.contains(&p)) && top(plan, &n);
        direction |= crate::mode::style(plan, &n, StyleId::Direction).is_some();
        if marked(plan, &n) {
            if let Some(pad) = padding_bottom(plan, &n).filter(|p| !p.is_empty()) {
                add(site, 0, pad);
            }
        }
    }
    for site in &symbols {
        let n = plan.node(*site);
        if says(plan, &n, &[StyleId::ColumnGap]) {
            if let Some(gap) = fixed_length(plan, &n, StyleId::ColumnGap) {
                add(site.0 as usize, 1, gap);
            }
        }
    }
    let flags = k::flags(&[!cards.is_empty(), has_top, direction, !symbols.is_empty()]);
    k::bytes("sheet", |dst| {
        k::web_grouped_emit(styles, flags, &words, &data, dst).unwrap()
    })
}

fn symbol(plan: &Plan, site: usize, source: &str) -> Option<(NodesId, &'static str)> {
    let n = plan.node(NodesId(site as u32));
    let owner = parent(plan, n.parent, n.arm)?;
    let sized = says(
        plan,
        &n,
        &[StyleId::Width, StyleId::Height, StyleId::ObjectFit],
    );
    match crate::windows_k::web_grouped_symbol_mark(
        source.as_bytes(),
        marked(plan, &plan.node(owner)),
        sized,
    )
    .unwrap()
    {
        0 => None,
        1 => Some((owner, "lead")),
        2 => Some((owner, "accessory")),
        _ => unreachable!(),
    }
}

pub(crate) fn row(plan: &Plan, site: usize) -> String {
    let n = plan.node(NodesId(site as u32));
    let flags = crate::windows_k::flags(&[
        top(plan, &n),
        bottom(plan, &n),
        padding_bottom(plan, &n).is_some_and(|s| !s.is_empty()),
        says(plan, &n, &[StyleId::ColumnGap]),
    ]);
    crate::windows_k::bytes("row", |dst| {
        crate::windows_k::web_grouped_row(site as u32, flags, dst).unwrap()
    })
}

pub(crate) fn selected(plan: &exact_plan::Plan) -> bool {
    let rows: Vec<_> = plan
        .bindings
        .iter()
        .map(|b| ((b.kind as u32) << 16) | b.id as u32)
        .collect();
    crate::windows_k::web_grouped_selected(&rows).unwrap()
}

fn runs(plan: &Plan, card: Option<NodesId>, arm: Option<ArmsId>, initial: u8) -> Result<u8, usize> {
    assert_eq!(initial, 0);
    let mut words = Vec::new();
    encode_children(plan, card, arm, &mut words);
    let answer = crate::windows_k::web_grouped_runs(&words).unwrap();
    crate::windows_k::observed("runs");
    match answer {
        -1 => Ok(0),
        site => Err(site.try_into().unwrap()),
    }
}

fn encode_children(plan: &Plan, card: Option<NodesId>, arm: Option<ArmsId>, dst: &mut Vec<u32>) {
    let nodes = plan
        .nodes_at(card, arm)
        .map(|(site, n)| (n.order, site, true));
    let regions = plan
        .regions_at(card, arm)
        .map(|(site, r)| (r.order, site, false));
    let mut rows = nodes.chain(regions).collect::<Vec<_>>();
    rows.sort_unstable();
    for (_, site, node) in rows {
        if node {
            let n = plan.node(NodesId(site as u32));
            let (show, hide) = visibility(plan, &n);
            let aria =
                crate::projection::props::binding(plan, site, PropId::AccessibilityElementsHidden)
                    .and_then(|b| crate::expr::constant(plan, b.expr, &Default::default()))
                    == Some(Value::Bool(true));
            dst.extend([
                0,
                site as u32,
                crate::windows_k::flags(&[
                    show,
                    hide,
                    top(plan, &n),
                    marked(plan, &n),
                    bottom(plan, &n),
                    aria,
                ]),
            ]);
        } else {
            let region = &plan.regions[site];
            let value = crate::expr::constant(plan, region.subject, &Default::default());
            let (kind, repeat, which) = match (region.kind, value) {
                (RegionKind::When, Some(Value::Bool(on))) => (1, 1, Some(usize::from(!on))),
                (RegionKind::Match, Some(Value::Option(v))) => {
                    (1, 1, Some(usize::from(v.is_none())))
                }
                (RegionKind::Each, Some(Value::List(v))) => (1, v.len() as u32, None),
                (RegionKind::Each, _) => (2, 0, None),
                _ => (1, 1, None),
            };
            let at = dst.len();
            dst.extend([kind, 0, repeat]);
            for (j, (_, id)) in region
                .arms
                .iter()
                .enumerate()
                .filter(|(i, _)| which.is_none_or(|a| a == *i))
                .enumerate()
            {
                if j > 0 {
                    dst.extend([3, 0, 0]);
                }
                encode_children(plan, None, Some(id), dst);
            }
            dst.extend([4, 0, 0]);
            dst[at + 1] = dst.len() as u32;
        }
    }
}
