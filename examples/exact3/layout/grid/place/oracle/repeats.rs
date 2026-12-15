mod style {
    include!(concat!(env!("GRID_REF"), "/src/style.rs"));
}
mod tracks {
    include!(concat!(env!("GRID_REF"), "/src/tracks.rs"));
}
mod geometry {
    include!(concat!(env!("GRID_REF"), "/src/geometry.rs"));
}
use crate::style::{as_self, resolve_alignment, ContentAlign};
use geometry::BoxGeometry;
use placement::MAX_GRID_TRACKS;

mod repeat {
    include!(concat!(env!("GRID_REF"), "/src/repeat.rs"));

    fn code<T>(result: &Result<T, LayoutRefusal>) -> u32 {
        match result {
            Ok(_) => 1,
            Err(LayoutRefusal::UnsupportedSpace) => 2,
            Err(LayoutRefusal::GridTrackLimit { maximum: 4096 }) => 3,
            Err(LayoutRefusal::InvalidLength(UnitDiagnostic::NanInput)) => 4,
            _ => panic!(),
        }
    }

    fn sample(style: &BoxStyle, axis: usize, basis: Option<i32>) {
        let calc = CalcTable::default();
        let mut space = ConstraintSpace::default();
        space.fixed[axis] = basis.map(|raw| (LayoutUnit::from_raw(raw), Definite(true)));
        let kind = QuestionKind::Layout(space);
        let public = exact_layout_grid::auto_repeat_count(style, axis, &kind, &calc);
        let geo = BoxGeometry::new(style, &kind, &calc).unwrap();
        trace(style, axis, &geo, &calc, Some(public));
    }

    pub(crate) fn trace(
        style: &BoxStyle,
        axis: usize,
        geo: &BoxGeometry,
        calc: &CalcTable,
        public: Option<Result<usize, LayoutRefusal>>,
    ) {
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
                let counted = public.unwrap_or_else(|| match r {
                    None => Err(LayoutRefusal::UnsupportedSpace),
                    Some(group) => result.map(|_| plan.expanded / group.tracks.len()),
                });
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

    pub fn cases() {
        use LengthValue::Px;
        let len = |v| GridTrackSize::Length(Px(v));
        let mut s = BoxStyle {
            display: Display::Grid,
            ..Default::default()
        };
        sample(&s, 0, None);
        s.grid.columns = vec![len(10.); 2];
        s.grid_container.auto_repeat[0] = Some(GridAutoRepeat {
            at: 1,
            tracks: vec![len(10.), len(20.)],
            fit: true,
        });
        s.gap[0] = Px(5.);
        for width in [0, 104, 105, 145] {
            sample(&s, 0, Some(width * 64));
        }
        let mut s = BoxStyle {
            display: Display::InlineGrid,
            ..Default::default()
        };
        s.max_size[0] = Px(5000.);
        s.grid_container.auto_repeat[0] = Some(GridAutoRepeat {
            at: 0,
            tracks: vec![GridTrackSize::Length(LengthValue::Percent(0.5))],
            fit: false,
        });
        sample(&s, 0, None);
        let mut seed = 0x5eedu32;
        for i in 0..48 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut s = BoxStyle {
                display: Display::Grid,
                ..Default::default()
            };
            let axis = i % 2;
            let mut fixed = vec![len((i % 13) as f32); i % 3];
            let mut tracks = vec![len((seed % 27) as f32); 1 + i % 4];
            let mut at = 0;
            let mut basis = Some((seed % 120000) as i32);
            s.gap[axis] = Px((i % 7) as f32 - 2.);
            match i {
                0 => tracks.clear(),
                1 => at = 2,
                2 => fixed = vec![len(1.); 4097],
                3 => fixed = vec![len(1.); 4096],
                4 => s.gap[axis] = Px(f32::NAN),
                5 => fixed[1] = GridTrackSize::Fr(f32::NAN),
                6 => tracks[1] = len(f32::NAN),
                7 => basis = None,
                8 | 9 => {
                    basis = None;
                    s.min_size[axis] = Px(132.);
                }
                10..=12 => {
                    fixed.clear();
                    tracks = vec![len(0.)];
                    s.gap[axis] = Px(0.);
                    basis = Some(64 * (4096 + i as i32 - 11));
                }
                13 => {
                    basis = None;
                    s.gap[axis] = Px(f32::NAN);
                }
                14 => {
                    basis = None;
                    s.max_size[axis] = Px(200.);
                }
                15 => basis = Some(i32::MAX),
                16 => {
                    tracks = vec![len(0.5)];
                    basis = Some(1024);
                    s.gap[axis] = Px(-5.);
                }
                _ => {}
            }
            if axis == 0 {
                s.grid.columns = fixed;
            } else {
                s.grid.rows = fixed;
            }
            s.grid_container.auto_repeat[axis] = Some(GridAutoRepeat {
                at,
                tracks,
                fit: axis == 0,
            });
            sample(&s, axis, basis);
        }
    }
}
