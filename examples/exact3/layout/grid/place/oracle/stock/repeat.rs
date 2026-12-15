fn code<T>(result: &Result<T, LayoutRefusal>) -> u32 {
    match result {
        Ok(_) => 1,
        Err(LayoutRefusal::UnsupportedSpace) => 2,
        Err(LayoutRefusal::GridTrackLimit { maximum: 4096 }) => 3,
        Err(LayoutRefusal::InvalidLength(UnitDiagnostic::NanInput)) => 4,
        _ => panic!(),
    }
}

fn trace(style: &BoxStyle, axis: usize, geo: &BoxGeometry, calc: &CalcTable) {
    let [min, max] = geo.limits[axis];
    let basis = geo.basis[axis];
    let limit = basis
        .or((max != LayoutUnit::MAX).then_some(max))
        .or((min != LayoutUnit::ZERO).then_some(min));
    let gap = resolve_length(style.gap[axis], limit, &calc);
    let fixed = [&style.grid.columns, &style.grid.rows][axis];
    let r = style.grid_container.auto_repeat[axis].as_ref();
    let (at, n, fit) = r.map_or((0, 0, false), |v| (v.at, v.tracks.len(), v.fit));
    let mut plan = RepeatPlan::default();
    let mut fields = vec![
        axis as i64,
        r.is_some() as i64,
        fixed.len() as i64,
        at as i64,
        n as i64,
        fit as i64,
        basis.is_some() as i64,
        basis.unwrap_or_default().raw() as i64,
        min.raw() as i64,
        max.raw() as i64,
        limit.is_some() as i64,
        limit.unwrap_or_default().raw() as i64,
        gap.unwrap_or_default().unwrap_or_default().raw() as i64,
        0,
        0,
    ];
    loop {
        let value = fixed
            .iter()
            .chain(r.into_iter().flat_map(|v| v.tracks.iter()))
            .nth(plan.index)
            .map_or(Ok(0), |t| tracks::counting_breadth(t, limit, &calc));
        let result = plan.step(style, axis, &geo, &calc);
        let status = if result == Ok(false) {
            0
        } else {
            code(&result)
        };
        fields.extend([
            value.unwrap_or_default(),
            (gap.is_ok() && (limit.is_none() || value.is_ok())) as i64,
            status as i64,
            plan.index as i64,
            plan.explicit_size,
            plan.repeat_size,
            plan.expanded as i64,
        ]);
        if status != 0 {
            let counted = match r {
                None => Err(LayoutRefusal::UnsupportedSpace),
                Some(group) => result.map(|_| plan.expanded / group.tracks.len()),
            };
            fields[13] = code(&counted) as i64;
            fields[14] = counted.unwrap_or_default() as i64;
            break;
        }
    }
    let range = plan.fit_range(r);
    fields.extend([
        plan.count(fixed.len()) as i64,
        range.is_some() as i64,
        range.clone().map_or(0, |v| v.start),
        range.map_or(0, |v| v.end),
    ]);
    let last = plan.count(fixed.len()) as i64;
    for i in [
        -1,
        0,
        at as i64 - 1,
        at as i64,
        at as i64 + 1,
        at as i64 + 2,
        last - 1,
        last,
        i64::MAX,
    ] {
        let found = plan.track(i, fixed, r);
        let mut answer = [i, 0, 0, 0];
        if let Some(t) = found {
            let locate = |s: &[GridTrackSize]| s.iter().position(|u| std::ptr::eq(u, t));
            answer[1] = 1;
            if let Some(j) = locate(fixed) {
                answer[3] = j as i64;
            } else {
                answer[2] = 1;
                answer[3] = locate(&r.unwrap().tracks).unwrap() as i64;
            }
        }
        fields.extend(answer);
    }
    crate::placement::print_case("repeat", fields);
}

impl RepeatPlan {
    pub(crate) fn observe(
        &self,
        style: &BoxStyle,
        axis: usize,
        geo: &BoxGeometry,
        calc: &CalcTable,
    ) {
        if self.index == 0 {
            trace(style, axis, geo, calc);
        }
    }
}
