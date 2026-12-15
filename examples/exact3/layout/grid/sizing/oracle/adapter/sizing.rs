use crate::{repeat::RepeatPlan, style::ContentAlign, tracks::*};
use alloc::collections::BTreeMap;
use core::{cell::RefCell, ops::Range};
use exact_layout::*;
use gd_sizing::host::Session;

pub(crate) enum Progress {
    Refused(LayoutRefusal),
    Continue,
    Collect(usize),
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ContributionNeed {
    None,
    MinOnly,
    Full,
}

fn session() -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    assert!(s.check_products(0, cfg!(debug_assertions)).unwrap());
    s
}

fn breadth(b: Breadth) -> [u64; 4] {
    match b {
        Breadth::Fixed(x) => [0, x.raw() as u64, 0, 0],
        Breadth::Auto => [1, 0, 0, 0],
        Breadth::MinContent => [2, 0, 0, 0],
        Breadth::MaxContent => [3, 0, 0, 0],
        Breadth::Fit(x) => [4, x.raw() as u64, 0, 0],
        Breadth::Flex(w) => [5, 0, w as u64, (w >> 64) as u64],
    }
}

fn track(t: &Track) -> [u64; 14] {
    let [a, b, c, d] = breadth(t.min);
    let [e, f, g, h] = breadth(t.max);
    [
        a,
        b,
        c,
        d,
        e,
        f,
        g,
        h,
        t.base.raw() as u64,
        t.limit.is_some() as u64,
        t.limit.unwrap_or_default().raw() as u64,
        t.start as u64,
        t.collapsed as u64,
        t.fr_frozen as u64,
    ]
}

pub(crate) struct AxisSizing {
    session: RefCell<Session>,
    basis: Option<LayoutUnit>,
    configured: bool,
    pub ratio_minimum: bool,
    pub fit_range: Option<Range<i64>>,
    pub inner: LayoutUnit,
    pub cyclic_percentages: bool,
}

impl AxisSizing {
    pub fn new(
        bounds: Range<i64>,
        gap: LayoutUnit,
        basis: Option<LayoutUnit>,
        limits: [LayoutUnit; 2],
        min_content: bool,
        align: ContentAlign,
    ) -> Self {
        let mut s = session();
        assert!(s
            .init(
                0,
                bounds.start,
                bounds.end,
                gap.raw(),
                basis.is_some(),
                basis.unwrap_or_default().raw(),
                limits[0].raw(),
                limits[1].raw(),
                min_content,
                align as u32
            )
            .unwrap());
        Self {
            session: RefCell::new(s),
            basis,
            configured: false,
            ratio_minimum: false,
            fit_range: None,
            inner: LayoutUnit::ZERO,
            cyclic_percentages: false,
        }
    }

    pub fn step(
        &mut self,
        ctx: &StepContext<'_>,
        axis: usize,
        item_count: usize,
        repeat: &RepeatPlan,
        coverage: Option<&BTreeMap<i64, i64>>,
        #[cfg(debug_assertions)] budget: &mut Budget,
    ) -> Progress {
        let s = self.session.get_mut();
        if !self.configured {
            let fit = self.fit_range.clone().unwrap_or_default();
            assert!(s
                .options(
                    0,
                    self.ratio_minimum as u8,
                    self.cyclic_percentages as u8,
                    self.fit_range.is_some() as u8,
                    fit.start,
                    fit.end
                )
                .unwrap());
            self.configured = true;
        }
        let mut request = [0];
        let mut data = [0; 14];
        let mut cycle = false;
        let mut delta = 0;
        let mut error = None;
        if s.request_line(0, &mut request).unwrap() {
            let line = request[0];
            let style = ctx.tree.style(ctx.node);
            let fixed = [&style.grid.columns, &style.grid.rows][axis];
            delta = coverage
                .and_then(|m| m.get(&line))
                .copied()
                .unwrap_or_default();
            let explicit =
                repeat.track(line, fixed, style.grid_container.auto_repeat[axis].as_ref());
            match Track::new(
                line,
                (repeat.count(fixed.len()), explicit),
                &style.grid_container.auto_tracks[axis],
                self.basis,
                ctx.tree.calc_table(),
            ) {
                Ok((t, c)) => {
                    data = track(&t);
                    cycle = c;
                }
                Err(e) => error = Some(LayoutRefusal::InvalidLength(e)),
            }
        }
        let mut result = [0; 5];
        assert!(s
            .step(
                0,
                item_count.try_into().unwrap(),
                &data,
                delta,
                cycle,
                error.is_some(),
                &mut result
            )
            .unwrap());
        self.inner = LayoutUnit::from_raw(result[2] as i32);
        self.cyclic_percentages = result[3] != 0;
        #[cfg(debug_assertions)]
        {
            budget.layout_work.grid_limit_tracks += u32::try_from(result[4]).unwrap();
        }
        match result[0] {
            4 => panic!("flex arithmetic overflow"),
            0 if result[1] == u64::from(u32::MAX) => panic!("axis allocation failure"),
            0 => Progress::Refused(error.unwrap()),
            1 => Progress::Continue,
            2 => Progress::Collect(usize::try_from(result[1]).unwrap()),
            3 => Progress::Done,
            _ => unreachable!(),
        }
    }

    pub fn intrinsic_or_flexible(&self, span: &Range<usize>) -> bool {
        match self
            .session
            .borrow_mut()
            .intrinsic(
                0,
                span.start.try_into().unwrap(),
                span.end.try_into().unwrap(),
            )
            .unwrap()
        {
            0 => false,
            1 => true,
            _ => panic!("intrinsic span out of bounds"),
        }
    }

    pub fn contribution_need(&self, span: &Range<usize>) -> ContributionNeed {
        match self
            .session
            .borrow_mut()
            .need(
                0,
                span.start.try_into().unwrap(),
                span.end.try_into().unwrap(),
            )
            .unwrap()
        {
            0 => ContributionNeed::None,
            1 => ContributionNeed::MinOnly,
            2 => ContributionNeed::Full,
            _ => panic!("contribution span out of bounds"),
        }
    }

    pub fn contribution(&mut self, span: Range<usize>, c: Contribution) {
        let (last, [a, b]) = c.baseline.unwrap_or_default();
        let data = [
            c.baseline.is_some() as u64,
            last as u64,
            a.raw() as u64,
            b.raw() as u64,
            c.specified_size as u64,
            c.cap_automatic_minimum as u64,
            c.minimum.raw() as u64,
            c.authored_minimum.raw() as u64,
            c.explicit_minimum.raw() as u64,
            c.min_content.raw() as u64,
            c.max_content.raw() as u64,
            c.fixed_max.is_some() as u64,
            c.fixed_max.unwrap_or_default().raw() as u64,
        ];
        assert!(self
            .session
            .get_mut()
            .contribute(
                0,
                span.start.try_into().unwrap(),
                span.end.try_into().unwrap(),
                &data
            )
            .unwrap());
    }

    pub fn needs_definite_pass(&self) -> bool {
        self.session.borrow_mut().another(0).unwrap()
    }

    pub fn area(&self, span: Range<usize>) -> (i64, LayoutUnit) {
        let mut dst = [0; 2];
        assert!(self
            .session
            .borrow_mut()
            .area(
                0,
                span.start.try_into().unwrap(),
                span.end.try_into().unwrap(),
                &mut dst
            )
            .unwrap());
        (dst[0] as i64, LayoutUnit::from_raw(dst[1] as i32))
    }

    pub fn track_span(&self) -> Option<[i64; 2]> {
        let mut dst = [0; 2];
        self.session
            .borrow_mut()
            .edges(0, &mut dst)
            .unwrap()
            .then_some(dst.map(|x| x as i64))
    }

    pub fn positioned_edge(&self, line: i64, start: bool) -> Option<LayoutUnit> {
        let x = self
            .session
            .borrow_mut()
            .edge(0, line, start, cfg!(debug_assertions))
            .unwrap();
        if x == i64::MAX {
            panic!("line offset overflow")
        }
        i32::try_from(x).ok().map(LayoutUnit::from_raw)
    }
}

pub(crate) fn finalize_simple_tracks(
    tracks: &mut [Track],
    gap: LayoutUnit,
    basis: Option<LayoutUnit>,
    min: LayoutUnit,
    max: LayoutUnit,
    align: ContentAlign,
) -> LayoutUnit {
    let mut s = session();
    i32::try_from(tracks.len()).expect("axis exceeds arena capacity");
    for t in tracks.iter() {
        assert!(s.append(0, &track(t)).unwrap());
    }
    let inner = s
        .finish(
            0,
            gap.raw(),
            basis.is_some(),
            basis.unwrap_or_default().raw(),
            min.raw(),
            max.raw(),
            align as u32,
        )
        .unwrap();
    assert_ne!(inner, i64::MAX, "flex arithmetic overflow");
    let raw = i32::try_from(inner).expect("axis allocation failure");
    for (i, t) in tracks.iter_mut().enumerate() {
        let mut dst = [0; 3];
        assert!(s.read(0, i.try_into().unwrap(), &mut dst).unwrap());
        t.base = LayoutUnit::from_raw(dst[0] as i32);
        t.start = dst[1] as i64;
        t.fr_frozen = dst[2] != 0;
    }
    LayoutUnit::from_raw(raw)
}
