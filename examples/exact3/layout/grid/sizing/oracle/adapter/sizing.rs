use crate::{repeat::RepeatPlan, style::ContentAlign, tracks::*};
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

// Rust's sizing arithmetic panics on overflow only where the build has
// overflow checks, which stable Rust cannot name in cfg. K stops where the
// first Rust operation overflows (kind 1 multiply, 2 add, 3 negate, 4
// subtract), leaving Rust's state at that point. The adapter then performs
// that operation with Rust's own operator: with overflow checks it panics as
// the original does, with the same message; otherwise it wraps, returns, and
// K resumes with wrapping arithmetic. Nothing is kept between calls: the
// layout crates allow no process state.
fn overflow(kind: u64) {
    use core::hint::black_box;
    match kind {
        1 => drop(black_box(black_box(i128::MAX) * black_box(2))),
        2 => drop(black_box(black_box(i128::MAX) + black_box(1))),
        3 => drop(black_box(-black_box(i128::MIN))),
        4 => drop(black_box(black_box(i64::MIN) - black_box(1))),
        _ => unreachable!("unknown overflow kind"),
    }
}

// Rust indexes past a row where K answered false, and K reported the row's
// length and the index. The adapter performs that index with Rust's own
// bounds check, so the panic is Rust's, with Rust's message. A poisoned
// session (K could not allocate) reports no row.
fn out_of_bounds(s: &mut Session) -> ! {
    use core::hint::black_box;
    let mut row = [0; 2];
    if !s.fault(0, &mut row).unwrap() {
        panic!("axis allocation failure");
    }
    let rows = vec![(); usize::try_from(row[0]).unwrap()];
    let _ = rows[black_box(usize::try_from(row[1]).unwrap())];
    unreachable!("K reported an index inside the rows")
}

fn session(checked: bool) -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    assert!(s.check_products(0, checked).unwrap());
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
        // Steps stop where Rust's arithmetic first overflows, until a stop
        // shows that this build wraps.
        let mut s = session(true);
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
        coverage: &crate::placement::Placement,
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
        // The placement owner's reply for the line: 1 absent, 2 a stored
        // delta. K decides what an absent line contributes.
        let (mut covered, mut value) = (1, 0);
        let mut error = None;
        if s.request_line(0, &mut request).unwrap() {
            let line = request[0];
            let style = ctx.tree.style(ctx.node);
            let fixed = [&style.grid.columns, &style.grid.rows][axis];
            if let Some(delta) = coverage.covered_line(axis, line) {
                (covered, value) = (2, delta);
            }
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
        let mut result = [0; 6];
        let mut run = |s: &mut Session, result: &mut [u64; 6]| {
            assert!(s
                .step(0, item_count as u64, &data, covered, value, cycle, error.is_some(), result)
                .unwrap())
        };
        run(s, &mut result);
        if result[0] == 4 {
            // K stopped where Rust panics, with Rust's partial state and before
            // any field below changes. Rust's own operator decides: with
            // overflow checks it panics here; otherwise the build wraps and
            // the same step resumes with wrapping arithmetic.
            overflow(result[5]);
            assert!(s.wrapping(0).unwrap());
            run(s, &mut result);
        }
        self.inner = LayoutUnit::from_raw(result[2] as i32);
        self.cyclic_percentages = result[3] != 0;
        #[cfg(debug_assertions)]
        {
            budget.layout_work.grid_limit_tracks += u32::try_from(result[4]).unwrap();
        }
        match result[0] {
            0 if result[1] == u64::from(u32::MAX) => panic!("axis allocation failure"),
            // Rust indexes past its tracks here.
            5 => out_of_bounds(s),
            0 => Progress::Refused(error.unwrap()),
            1 => Progress::Continue,
            2 => Progress::Collect(usize::try_from(result[1]).unwrap()),
            3 => Progress::Done,
            _ => unreachable!(),
        }
    }

    pub fn intrinsic_or_flexible(&self, span: &Range<usize>) -> bool {
        let s = &mut *self.session.borrow_mut();
        match s
            .intrinsic(0, span.start.try_into().unwrap(), span.end.try_into().unwrap())
            .unwrap()
        {
            0 => false,
            1 => true,
            _ => out_of_bounds(s),
        }
    }

    pub fn contribution_need(&self, span: &Range<usize>) -> ContributionNeed {
        let s = &mut *self.session.borrow_mut();
        match s
            .need(0, span.start.try_into().unwrap(), span.end.try_into().unwrap())
            .unwrap()
        {
            0 => ContributionNeed::None,
            1 => ContributionNeed::MinOnly,
            2 => ContributionNeed::Full,
            _ => out_of_bounds(s),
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
        let s = self.session.get_mut();
        if !s
            .contribute(0, span.start.try_into().unwrap(), span.end.try_into().unwrap(), &data)
            .unwrap()
        {
            out_of_bounds(s);
        }
    }

    pub fn needs_definite_pass(&self) -> bool {
        self.session.borrow_mut().another(0).unwrap()
    }

    pub fn area(&self, span: Range<usize>) -> (i64, LayoutUnit) {
        let mut dst = [0; 2];
        let s = &mut *self.session.borrow_mut();
        let found = s
            .area(0, span.start.try_into().unwrap(), span.end.try_into().unwrap(), &mut dst)
            .unwrap();
        if !found {
            if dst[0] == 4 {
                // Rust subtracts one from an end of zero before indexing.
                overflow(4);
            }
            out_of_bounds(s);
        }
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
        let mut s = self.session.borrow_mut();
        let mut x = s.edge(0, line, start, true).unwrap();
        if x == i64::MAX {
            // Rust subtracts the first line from this one and K found that
            // the subtraction overflows.
            overflow(4);
            x = s.edge(0, line, start, false).unwrap();
        }
        i32::try_from(x).ok().map(LayoutUnit::from_raw)
    }
}

fn simple(
    tracks: &[Track],
    checked: bool,
    gap: LayoutUnit,
    basis: Option<LayoutUnit>,
    min: LayoutUnit,
    max: LayoutUnit,
    align: ContentAlign,
) -> (Session, i64) {
    let mut s = session(checked);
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
    (s, inner)
}

fn read_back(s: &mut Session, tracks: &mut [Track]) {
    for (i, t) in tracks.iter_mut().enumerate() {
        let mut dst = [0; 3];
        assert!(s.read(0, i.try_into().unwrap(), &mut dst).unwrap());
        t.base = LayoutUnit::from_raw(dst[0] as i32);
        t.start = dst[1] as i64;
        t.fr_frozen = dst[2] != 0;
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
    let (mut s, mut inner) = simple(tracks, true, gap, basis, min, max, align);
    if inner == i64::MAX {
        // The checked run stopped where Rust's arithmetic first overflows.
        // Compute the wrapping answer from the untouched input, leave the
        // tracks as Rust leaves them at that point, then let Rust decide.
        let kind = s.overflow(0).unwrap();
        let (release, wrapped) = simple(tracks, false, gap, basis, min, max, align);
        read_back(&mut s, tracks);
        overflow(kind.into());
        (s, inner) = (release, wrapped);
    }
    let raw = i32::try_from(inner).expect("axis allocation failure");
    read_back(&mut s, tracks);
    LayoutUnit::from_raw(raw)
}
