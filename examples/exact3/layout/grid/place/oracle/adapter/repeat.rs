use super::*;
use core::ops::Range;
use gd_place as k;

pub fn auto_repeat_count(
    style: &BoxStyle,
    axis: usize,
    kind: &QuestionKind,
    calc: &CalcTable,
) -> Result<usize, LayoutRefusal> {
    let repeat = style
        .grid_container
        .auto_repeat
        .get(axis)
        .and_then(Option::as_ref);
    if !k::gd_repeat_needs_geometry(axis.try_into().unwrap_or(u32::MAX), repeat.is_some() as u32)
        .unwrap()
    {
        return Err(LayoutRefusal::UnsupportedSpace);
    }
    let geometry = BoxGeometry::new(style, kind, calc).map_err(LayoutRefusal::InvalidLength)?;
    let mut plan = RepeatPlan::default();
    while !plan.step(style, axis, &geometry, calc)? {}
    Ok(
        k::gd_auto_repeat_count(&plan.0, repeat.unwrap().tracks.len().try_into().unwrap()).unwrap()
            as usize,
    )
}

pub(crate) struct RepeatPlan(k::GdRepeatPlan);

impl Default for RepeatPlan {
    fn default() -> Self {
        Self(k::gd_repeat_plan_default().unwrap())
    }
}

impl RepeatPlan {
    pub fn step(
        &mut self,
        style: &BoxStyle,
        axis: usize,
        geometry: &BoxGeometry,
        calc: &CalcTable,
    ) -> Result<bool, LayoutRefusal> {
        let fixed = [&style.grid.columns, &style.grid.rows][axis];
        let r = style.grid_container.auto_repeat[axis].as_ref();
        let [min, max] = geometry.limits[axis];
        let basis = geometry.basis[axis];
        let (fixed_len, at, tracks) = if let Some(repeat) = r {
            match (
                u32::try_from(fixed.len()),
                u32::try_from(repeat.at),
                u32::try_from(repeat.tracks.len()),
            ) {
                (Ok(n), Ok(at), Ok(tracks)) => (n, at, tracks),
                _ => {
                    return Err(
                        match k::gd_repeat_oversize(
                            fixed.len() as u64,
                            repeat.at as u64,
                            repeat.tracks.len() as u64,
                        )
                        .unwrap()
                        {
                            2 => LayoutRefusal::UnsupportedSpace,
                            3 => placement::track_limit(),
                            _ => unreachable!(),
                        },
                    )
                }
            }
        } else {
            // No repeat consumes any fixed tracks in step. The frame gets
            // the original length separately when it calls count.
            (0, 0, 0)
        };
        let input = k::GdRepeatAxis {
            present: r.is_some() as u32,
            fixed: fixed_len,
            at,
            tracks,
            has_basis: basis.is_some() as u32,
            basis: basis.unwrap_or_default().raw(),
            minimum: min.raw(),
            maximum: max.raw(),
        };
        let request = k::gd_repeat_request(&self.0, &input, false).unwrap();
        let limit = (request.has_limit != 0).then(|| LayoutUnit::from_raw(request.limit));
        let lengths = (|| {
            if request.status != 5 {
                return Ok((0, 0));
            }
            let gap = resolve_length(style.gap[axis], limit, calc)?.unwrap_or_default();
            let i = request.index as usize;
            let px = match request.source {
                1 => tracks::counting_breadth(&fixed[i], limit, calc)?,
                2 => tracks::counting_breadth(&r.unwrap().tracks[i], limit, calc)?,
                _ => 0,
            };
            Ok((gap.raw(), px))
        })();
        let (gap, px) = lengths.unwrap_or_default();
        match k::gd_repeat_plan_step(&mut self.0, &input, &request, gap, px, lengths.is_ok())
            .unwrap()
        {
            0 => Ok(false),
            1 => Ok(true),
            2 => Err(LayoutRefusal::UnsupportedSpace),
            3 => Err(placement::track_limit()),
            4 => Err(LayoutRefusal::InvalidLength(lengths.unwrap_err())),
            _ => unreachable!(),
        }
    }

    pub fn count(&self, fixed: usize) -> usize {
        match u32::try_from(fixed) {
            Ok(n) if n <= u32::MAX - self.0.expanded => {
                k::gd_repeat_plan_count(&self.0, n).unwrap() as usize
            }
            _ => k::gd_repeat_host_count(&self.0, fixed as u64)
                .unwrap()
                .try_into()
                .unwrap(),
        }
    }

    pub fn fit_range(&self, r: Option<&GridAutoRepeat>) -> Option<Range<i64>> {
        let v = k::gd_repeat_plan_fit_range(
            &self.0,
            r.is_some_and(|r| r.fit),
            r.map_or(0, |r| r.at.try_into().unwrap()),
        )
        .unwrap();
        (v.first_tag != 0).then_some(v.first..v.last)
    }

    pub fn track<'a>(
        &self,
        index: i64,
        fixed: &'a [GridTrackSize],
        r: Option<&'a GridAutoRepeat>,
    ) -> Option<&'a GridTrackSize> {
        let v = k::gd_repeat_plan_track(
            &self.0,
            index,
            fixed.len().try_into().unwrap(),
            r.is_some(),
            r.map_or(0, |r| r.at.try_into().unwrap()),
            r.map_or(0, |r| r.tracks.len().try_into().unwrap()),
        )
        .unwrap();
        match (v.present, v.repeated) {
            (0, _) => None,
            (_, 0) => fixed.get(v.index as usize),
            _ => r?.tracks.get(v.index as usize),
        }
    }
}
