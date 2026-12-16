// Built with the original grid module and the adapter in separate namespaces.
// Both receive fresh inputs made from exactly the same descriptors. A panic
// is a result: both sides must panic or both must answer the same values.
use super::*;
use core::ops::Range;
use std::panic::{catch_unwind, AssertUnwindSafe};
use style::ContentAlign;
use tracks::{Breadth, Contribution, Track, ONE_FR};
use GridTrackSize as G;

// The panic hook is silenced for expected panics, so a difference exits here.
fn fail(message: String) -> ! {
    eprintln!("{message}");
    std::process::exit(1)
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn weight(&mut self) -> i128 {
        let n = self.next();
        let k = (n >> 9) as i128;
        match n % 20 {
            0..=2 => i128::MAX,
            3 => i128::MIN,
            4 => i128::MAX - k,
            5 => i128::MIN + k,
            6 => 0,
            7 => 1,
            8 => -1,
            9 => -ONE_FR * (1 + k % 5),
            10 => ONE_FR + k % 3 - 1,
            11 => ONE_FR / 3,
            12 => (1i128 << (k % 127)) + k % 3 - 1,
            13 => (k % 8) * ONE_FR,
            14 => {
                (f64::from(f32::from_bits((self.next() as u32) & 0x7fff_ffff)) * ONE_FR as f64)
                    as i128
            }
            15..=16 => i128::MAX / (2 + k % 256) + k % 3 - 1,
            _ => ((self.next() as i128) << 64) | self.next() as i128,
        }
    }

    fn unit(&mut self) -> i32 {
        let v = self.next();
        match v % 16 {
            0 => i32::MIN,
            1 => i32::MAX,
            2 => -1,
            3..=4 => 0,
            5..=6 => 1,
            7 => v as i32,
            _ => ((v >> 8) % 512) as i32,
        }
    }

    fn content(&mut self) -> i32 {
        let v = self.next();
        match v % 24 {
            0 => i32::MAX,
            1 => i32::MAX - (v >> 40) as i32 % 64,
            2 => i32::MIN,
            3 => -(((v >> 8) % 64) as i32),
            4..=6 => 0,
            7..=9 => ((v >> 8) % 64000) as i32,
            _ => ((v >> 8) % 1200) as i32,
        }
    }

    // Factors at and beyond both ends of the clamp in Track::new.
    fn factor(&mut self) -> f32 {
        let v = self.next();
        match v % 24 {
            0 => 1.,
            1 => 2.,
            2 => 0.5,
            3 => 0.2,
            4 => 0.,
            5 => -1.,
            6 => 1048576.,
            7 => 1048577.,
            8 => 3e6,
            9 => 1e30,
            10 => f32::MAX,
            11 => 1. / 1048576.,
            12 => 1e-9,
            13 => f32::MIN_POSITIVE,
            14 => f32::from_bits((v >> 32) as u32 & 0x7f7f_ffff),
            15 => f32::NAN,
            16 => f32::INFINITY,
            17 => 1. / 3.,
            _ => ((v >> 8) % 64) as f32 / 8.,
        }
    }

    fn length(&mut self) -> LengthValue {
        let v = self.next();
        match v % 12 {
            0 => LengthValue::Percent([0., 0.5, 1., 1.5, -0.25][(v >> 8) as usize % 5]),
            1 => LengthValue::Px(1e12),
            2 => LengthValue::Px(-5.),
            3 => LengthValue::Auto,
            _ => LengthValue::Px(self.content() as f32 / 64.),
        }
    }

    fn breadth(&mut self, pair: bool) -> G {
        match self.below(if pair { 6 } else { 9 }) {
            0 => G::Auto,
            1 => G::MinContent,
            2 => G::MaxContent,
            3 => G::Length(self.length()),
            4 => G::Fr(self.factor()),
            5 => G::FitContent(self.length()),
            6 => G::MinMax(Box::new((self.breadth(true), self.breadth(true)))),
            7 => G::MinLength([self.length(), self.length()]),
            _ => G::Fr(self.factor()),
        }
    }
}

fn simple_tracks(input: &[(u64, i128, i32, i32, bool)]) -> Vec<Track> {
    input
        .iter()
        .map(|&(kind, w, b, l, frozen)| {
            let mut t = Track::collapsed();
            t.collapsed = kind % 32 == 0;
            t.min = if kind % 5 == 0 {
                Breadth::Fixed(LayoutUnit::from_raw(b))
            } else {
                Breadth::Auto
            };
            t.max = match kind % 7 {
                0 => Breadth::Auto,
                1 => Breadth::Fixed(LayoutUnit::from_raw(l)),
                2 => Breadth::Fit(LayoutUnit::from_raw(l)),
                _ => Breadth::Flex(w),
            };
            t.limit = (kind % 3 == 0).then_some(LayoutUnit::from_raw(l));
            t.base = LayoutUnit::from_raw(b);
            t.fr_frozen = frozen;
            t
        })
        .collect()
}

fn row(t: &Track) -> (i32, i64, bool, bool) {
    (t.base.raw(), t.start, t.fr_frozen, t.collapsed)
}

// A caught panic by its whole message. The adapter reproduces Rust's
// messages by performing Rust's own operation: the overflowing arithmetic
// (1 to 4 by operation) or the index past a row (any other message, by an
// FNV-1a hash of its text above 15).
fn panic_kind(e: Box<dyn std::any::Any + Send>) -> i64 {
    let text = e
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| e.downcast_ref::<String>().cloned())
        .unwrap_or_default();
    match ["multiply", "add", "negate", "subtract"]
        .iter()
        .position(|op| text == format!("attempt to {op} with overflow"))
    {
        Some(i) => i as i64 + 1,
        None => {
            let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
            });
            16 + (hash >> 4) as i64
        }
    }
}

// The return, or the kind of a caught panic, and the caller's rows after
// the call in either case: a panic must leave the same rows on both sides.
type SimpleResult = (Result<i32, i64>, Vec<(i32, i64, bool, bool)>);

macro_rules! simple_case {
    ($m:ident, $input:expr, $gap:expr, $basis:expr, $lo:expr, $hi:expr, $align:expr) => {{
        let mut ts = simple_tracks($input);
        let inner = catch_unwind(AssertUnwindSafe(|| {
            let raw = LayoutUnit::from_raw;
            $m::finalize_simple_tracks(&mut ts, raw($gap), $basis.map(raw), raw($lo), raw($hi), $align).raw()
        }))
        .map_err(panic_kind);
        (inner, ts.iter().map(row).collect::<Vec<_>>())
    }};
}

const ALIGN: [ContentAlign; 7] = [
    ContentAlign::Start,
    ContentAlign::End,
    ContentAlign::Center,
    ContentAlign::Between,
    ContentAlign::Around,
    ContentAlign::Evenly,
    ContentAlign::Stretch,
];

#[derive(Default)]
struct Totals {
    cases: usize,
    tracks: usize,
    max_weights: usize,
    min_weights: usize,
    frozen: usize,
    panics: usize,
    overflow_panics: usize,
}

struct Simple {
    input: Vec<(u64, i128, i32, i32, bool)>,
    gap: i32,
    basis: Option<i32>,
    lo: i32,
    hi: i32,
    align: ContentAlign,
}

fn simple_input(rng: &mut Rng, id: usize) -> Simple {
    let mut input = Vec::with_capacity(8);
    let len = 1 + rng.below(8);
    for i in 0..len {
        let mut w = rng.weight();
        if i == 0 && w <= 0 {
            w = i128::MAX;
        }
        // Kinds 3..6 are flexible; most rows keep the saturated search busy.
        let kind = if rng.below(4) == 0 { rng.next() } else { 3 + rng.below(4) * 105 };
        input.push((kind, w, rng.unit(), rng.unit(), rng.next() & 1 != 0));
    }
    let gap = if id % 2 == 0 { 0 } else { rng.unit() };
    let basis = match id % 6 {
        0 => Some(rng.unit()),
        1 => None,
        _ => Some((1 + rng.below(10000)) as i32),
    };
    let (lo, hi) = if id % 5 == 0 { (rng.unit(), rng.unit()) } else { (0, i32::MAX) };
    let align = ALIGN[rng.below(7) as usize];
    Simple { input, gap, basis, lo, hi, align }
}

fn simple_sweep(seed: u64, count: usize) -> Totals {
    let mut rng = Rng(seed);
    let mut n = Totals::default();
    for id in 0..count {
        let Simple { input, gap, basis, lo, hi, align } = simple_input(&mut rng, id);
        n.max_weights += input.iter().filter(|r| r.1 == i128::MAX).count();
        n.min_weights += input.iter().filter(|r| r.1 == i128::MIN).count();
        let r: SimpleResult = simple_case!(sizing, &input, gap, basis, lo, hi, align);
        let k: SimpleResult = simple_case!(candidate, &input, gap, basis, lo, hi, align);
        if r != k {
            fail(format!(
                "Rust {r:?}\nK    {k:?}\nfinalize case {id}, {input:?}, gap {gap}, basis {basis:?}, limits {lo} {hi}, align {}",
                align as u32
            ));
        }
        match k {
            (Ok(_), rows) => {
                n.frozen += rows.iter().filter(|t| t.2).count();
                n.tracks += rows.len();
            }
            (Err(kind), _) => {
                n.panics += 1;
                n.overflow_panics += usize::from((1..=4).contains(&kind));
            }
        }
        n.cases += 1;
    }
    n
}

struct Axis {
    first: i64,
    columns: Vec<G>,
    implicit: Vec<G>,
    count: i64,
    gap: i32,
    basis: Option<i32>,
    limits: [i32; 2],
    min: bool,
    align: ContentAlign,
    ratio: bool,
    fit: Option<Range<i64>>,
    coverage: BTreeMap<i64, i64>,
    items: usize,
    // Span draws and contributions handed out in order at each collect.
    offers: Vec<(u64, u64, bool, Contribution)>,
}

fn axis_input(rng: &mut Rng, id: usize) -> Axis {
    let unit = LayoutUnit::from_raw;
    let columns: Vec<G> = (0..rng.below(7)).map(|_| rng.breadth(false)).collect();
    let implicit: Vec<G> = (0..rng.below(3)).map(|_| rng.breadth(false)).collect();
    let first = match rng.below(8) {
        0 => -2,
        1 => 1,
        _ => 0,
    };
    let count = (columns.len() as i64 + rng.below(3) as i64 - 1).max(0);
    let basis = match id % 4 {
        0 | 1 => None,
        2 => Some(rng.content()),
        _ => Some((rng.below(4000)) as i32),
    };
    let limits = match rng.below(6) {
        0 => [rng.content(), rng.content()],
        1 => [rng.content(), i32::MAX],
        _ => [0, i32::MAX],
    };
    let fit = match rng.below(6) {
        0 => Some(first..first + count),
        1 => Some(first + 1..first + count),
        2 => {
            // Any sub-range, including empty, reversed and past the axis.
            let a = rng.below(count as u64 + 1) as i64;
            let b = rng.below(count as u64 + 2) as i64;
            Some(first + a..first + b)
        }
        _ => None,
    };
    // A second stream, keyed by the case, adds extreme values without moving
    // the main stream: deltas near the i64 ends (Rust release wraps their
    // sum) and item counts beyond u32.
    let mut extra = Rng((id as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut coverage = BTreeMap::new();
    if fit.is_some() || rng.below(8) == 0 {
        for line in first - 1..first + count + 1 {
            if rng.below(2) == 0 {
                let mut delta = rng.below(5) as i64 - 2;
                if extra.below(8) == 0 {
                    delta = [i64::MAX, i64::MIN, i64::MAX - 1, i64::MIN + 1, -i64::MAX, 1 << 62][extra.below(6) as usize];
                }
                coverage.insert(line, delta);
            }
        }
    }
    let huge = [1 << 32, (1 << 32) - 1, (1 << 32) + 1, usize::MAX];
    let mut items = if count == 0 { 0 } else { rng.below(12) as usize };
    if extra.below(if count == 0 { 4 } else { 8192 }) == 0 {
        items = huge[extra.below(4) as usize];
    }
    let offers = (0..16)
        .map(|_| {
            let baseline = (rng.below(4) == 0).then(|| (rng.below(2) == 1, [unit(rng.content()), unit(rng.content())]));
            let c = Contribution {
                baseline,
                specified_size: rng.below(2) == 1,
                cap_automatic_minimum: rng.below(2) == 0,
                minimum: unit(rng.content()),
                authored_minimum: unit(rng.content()),
                explicit_minimum: unit(rng.content()),
                min_content: unit(rng.content()),
                max_content: unit(rng.content()),
                fixed_max: (rng.below(4) == 0).then(|| unit(rng.content())),
            };
            (rng.next(), rng.next(), rng.below(16) == 0, c)
        })
        .collect();
    Axis {
        first,
        columns,
        implicit,
        count,
        gap: if rng.below(3) == 0 { rng.unit() } else { rng.below(40) as i32 },
        basis,
        limits,
        min: rng.below(3) == 0,
        align: ALIGN[rng.below(7) as usize],
        ratio: rng.below(5) == 0,
        fit,
        coverage,
        items,
        offers,
    }
}

const STEP_LIMIT: usize = 100_000;

// The stock module takes the map. The adapter borrows coverage through
// the placement accessor, answered here from the same map.
macro_rules! lend {
    (sizing, $map:expr) => {
        Some($map)
    };
    (candidate, $map:expr) => {
        &crate::lend::Placement(Some($map))
    };
}

macro_rules! axis_case {
    ($m:ident, $a:expr, $out:expr, $tally:expr) => {{
        let a: &Axis = $a;
        let out: &mut Vec<i64> = $out;
        let tally: &mut [usize; 4] = $tally;
        let mut tree = SimpleTree::default();
        let mut container = GridContainerStyle::default();
        container.auto_tracks[0] = a.implicit.clone();
        let node = tree.insert(
            None,
            BoxStyle {
                display: Display::Grid,
                grid: GridStyle {
                    columns: a.columns.clone(),
                    rows: vec![],
                },
                grid_container: container,
                ..Default::default()
            },
        );
        let arena = FragmentArena::default();
        let ctx = StepContext {
            prior: None,
            tree: &tree,
            arena: &arena,
            node,
            key: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let unit = LayoutUnit::from_raw;
        let repeat = RepeatPlan::default();
        let made = catch_unwind(AssertUnwindSafe(|| {
            let mut s = $m::AxisSizing::new(
                a.first..a.first + a.count,
                unit(a.gap),
                a.basis.map(unit),
                a.limits.map(unit),
                a.min,
                a.align,
            );
            s.ratio_minimum = a.ratio;
            s.fit_range = a.fit.clone();
            s
        }));
        match made {
            Err(_) => {
                out.push(-1);
                tally[2] += 1;
            }
            Ok(mut s) => {
                let n = a.count as usize;
                let mut collects = 0;
                let mut finished = false;
                for _ in 0..STEP_LIMIT {
                    let mut budget = Budget::new(1);
                    let progress = catch_unwind(AssertUnwindSafe(|| {
                        s.step(
                            &ctx,
                            0,
                            a.items,
                            &repeat,
                            lend!($m, &a.coverage),
                            #[cfg(debug_assertions)]
                            &mut budget,
                        )
                    }));
                    #[cfg(debug_assertions)]
                    out.push(i64::from(budget.layout_work.grid_limit_tracks));
                    let _ = &mut budget;
                    match progress {
                        Err(e) => {
                            out.push(-2);
                            out.push(panic_kind(e));
                            tally[2] += 1;
                            break;
                        }
                        Ok($m::Progress::Refused(e)) => {
                            out.push(-3);
                            tally[3] += 1;
                            out.push(format!("{e:?}").len() as i64);
                            break;
                        }
                        Ok($m::Progress::Done) => {
                            out.push(3);
                            tally[1] += 1;
                            finished = true;
                            break;
                        }
                        Ok($m::Progress::Continue) => out.push(1),
                        Ok($m::Progress::Collect(i)) => {
                            out.push(2 + 8 * i as i64);
                            let (x, y, force, c) = a.offers[collects % a.offers.len()];
                            collects += 1;
                            tally[0] += 1;
                            let start = (x % n as u64) as usize;
                            // Rarely an empty or reversed span, or one past the last line.
                            let span = match y % 64 {
                                0 => start..start,
                                1 => start..n + 1,
                                2 => start + 1..start,
                                _ => start..start + 1 + (y % (n - start) as u64) as usize,
                            };
                            let probe = catch_unwind(AssertUnwindSafe(|| {
                                (s.contribution_need(&span) as i64, s.intrinsic_or_flexible(&span))
                            }));
                            let (need, intrinsic) = match probe {
                                Ok(v) => v,
                                Err(e) => {
                                    out.push(-4);
                                    out.push(panic_kind(e));
                                    tally[2] += 1;
                                    break;
                                }
                            };
                            out.extend([span.start as i64, span.end as i64, need, intrinsic as i64]);
                            // The grid sends a contribution only for a placed span
                            // whose need is not None. `force` also sends one when the
                            // need is None. Empty and reversed spans are sent as
                            // Rust accepts them.
                            if need != 0 || force {
                                if let Err(e) = catch_unwind(AssertUnwindSafe(|| s.contribution(span, c))) {
                                    out.push(-5);
                                    out.push(panic_kind(e));
                                    tally[2] += 1;
                                    break;
                                }
                            }
                        }
                    }
                }
                // Every public field and query, also after a caught panic or a
                // refusal: the caller can still read them.
                out.push(s.inner.raw() as i64);
                out.push(s.cyclic_percentages as i64);
                out.push(s.ratio_minimum as i64);
                out.extend(s.fit_range.clone().map_or([0, 0, 0], |r| [1, r.start, r.end]));
                out.push(finished as i64);
                {
                    let summary = catch_unwind(AssertUnwindSafe(|| (s.needs_definite_pass(), s.track_span())));
                    match summary {
                        Ok((again, span)) => {
                            out.push(again as i64);
                            out.push(span.is_some() as i64);
                            out.extend(span.unwrap_or_default());
                        }
                        Err(e) => out.extend([-6, panic_kind(e)]),
                    }
                    for i in 0..n {
                        // Empty and reversed spans too: Rust answers any pair it
                        // can index and subtracts one from the end first.
                        for span in [i..i + 1, i..n, 0..i, i..i, n - 1..i] {
                            match catch_unwind(AssertUnwindSafe(|| s.area(span))) {
                                Ok((start, size)) => out.extend([start, size.raw() as i64]),
                                Err(e) => out.extend([-7, panic_kind(e)]),
                            }
                        }
                    }
                    let lines = (a.first - 2..=a.first + a.count + 2).chain([i64::MIN, i64::MAX]);
                    for line in lines {
                        for start in [false, true] {
                            out.push(match catch_unwind(AssertUnwindSafe(|| s.positioned_edge(line, start))) {
                                Ok(Some(v)) => v.raw() as i64,
                                Ok(None) => i64::MIN,
                                Err(e) => i64::MIN + 1 + panic_kind(e),
                            });
                        }
                    }
                }
            }
        }
    }};
}

fn axis_sweep(seed: u64, count: usize) -> ([usize; 4], usize) {
    let mut rng = Rng(seed);
    let mut saturated = 0;
    let mut tally = [0; 4];
    let mut other = [0; 4];
    let mut r = Vec::new();
    let mut k = Vec::new();
    for id in 0..count {
        let a = axis_input(&mut rng, id);
        r.clear();
        k.clear();
        axis_case!(sizing, &a, &mut r, &mut tally);
        axis_case!(candidate, &a, &mut k, &mut other);
        if r != k {
            fail(format!(
                "Rust {r:?}\nK    {k:?}\naxis case {id}: first {} count {} columns {:?} implicit {:?} gap {} basis {:?} limits {:?} min {} align {} ratio {} fit {:?} coverage {:?} items {}",
                a.first, a.count, a.columns, a.implicit, a.gap, a.basis, a.limits, a.min, a.align as u32,
                a.ratio, a.fit, a.coverage, a.items
            ));
        }
        saturated += usize::from(a.columns.iter().chain(&a.implicit).any(|c| {
            let big = |g: &G| matches!(g, G::Fr(f) if *f >= 1048576.);
            big(c) || matches!(c, G::MinMax(p) if big(&p.1))
        }));
    }
    assert_eq!(tally, other);
    (tally, saturated)
}

// Selected cases become owner-level vectors: the stock Rust answers of
// each call, in the words the adapter exchanges with the K session.
// oracle/cases.rs replays them against the K owner without Rust sizing.
fn breadth_words(b: Breadth) -> [u64; 4] {
    match b {
        Breadth::Fixed(x) => [0, x.raw() as u64, 0, 0],
        Breadth::Auto => [1, 0, 0, 0],
        Breadth::MinContent => [2, 0, 0, 0],
        Breadth::MaxContent => [3, 0, 0, 0],
        Breadth::Fit(x) => [4, x.raw() as u64, 0, 0],
        Breadth::Flex(w) => [5, 0, w as u64, (w >> 64) as u64],
    }
}

fn track_words(t: &Track) -> [i64; 14] {
    let [a, b, c, d] = breadth_words(t.min);
    let [e, f, g, h] = breadth_words(t.max);
    [a, b, c, d, e, f, g, h, t.base.raw() as u64, t.limit.is_some() as u64,
     t.limit.unwrap_or_default().raw() as u64, t.start as u64, t.collapsed as u64, t.fr_frozen as u64]
        .map(|w| w as i64)
}

fn contribution_words(c: &Contribution) -> [i64; 13] {
    let (last, [a, b]) = c.baseline.unwrap_or_default();
    [c.baseline.is_some() as i64, last as i64, a.raw().into(), b.raw().into(), c.specified_size as i64,
     c.cap_automatic_minimum as i64, c.minimum.raw().into(), c.authored_minimum.raw().into(),
     c.explicit_minimum.raw().into(), c.min_content.raw().into(), c.max_content.raw().into(),
     c.fixed_max.is_some() as i64, c.fixed_max.unwrap_or_default().raw().into()]
}

fn export_simple(c: &Simple) -> Vec<i64> {
    let mut ts = simple_tracks(&c.input);
    let mut out = vec![];
    for t in &ts {
        out.push(9);
        out.extend(track_words(t));
    }
    let raw = LayoutUnit::from_raw;
    let inner = sizing::finalize_simple_tracks(&mut ts, raw(c.gap), c.basis.map(raw), raw(c.lo), raw(c.hi), c.align);
    out.extend([10, c.gap.into(), c.basis.is_some() as i64, c.basis.unwrap_or_default().into(),
                c.lo.into(), c.hi.into(), c.align as i64, inner.raw().into()]);
    for (i, t) in ts.iter().enumerate() {
        out.extend([11, i as i64, t.base.raw().into(), t.start, t.fr_frozen as i64]);
    }
    out.push(8);
    out
}

fn export_axis(a: &Axis) -> Vec<i64> {
    let mut tree = SimpleTree::default();
    let mut container = GridContainerStyle::default();
    container.auto_tracks[0] = a.implicit.clone();
    let node = tree.insert(
        None,
        BoxStyle {
            display: Display::Grid,
            grid: GridStyle { columns: a.columns.clone(), rows: vec![] },
            grid_container: container,
            ..Default::default()
        },
    );
    let arena = FragmentArena::default();
    let ctx = StepContext {
        prior: None, tree: &tree, arena: &arena, node, key: None, child: None,
        child_proof: None, provisional: None, shaping: &[], inline_cache: None,
    };
    let unit = LayoutUnit::from_raw;
    let repeat = RepeatPlan::default();
    let basis = a.basis.map(unit);
    let fit = a.fit.clone().unwrap_or_default();
    let mut out = vec![0, a.first, a.first + a.count, a.gap.into(), a.basis.is_some() as i64,
        a.basis.unwrap_or_default().into(), a.limits[0].into(), a.limits[1].into(), a.min as i64,
        a.align as i64, a.ratio as i64, a.fit.is_some() as i64, fit.start, fit.end, a.items as i64];
    let mut s = sizing::AxisSizing::new(a.first..a.first + a.count, unit(a.gap), basis, a.limits.map(unit), a.min, a.align);
    s.ratio_minimum = a.ratio;
    s.fit_range = a.fit.clone();
    let style = tree.style(node);
    let fixed = &style.grid.columns;
    let n = a.count as usize;
    let mut collects = 0;
    for step in 0.. {
        assert!(step < STEP_LIMIT);
        out.push(1);
        if step < n {
            let line = a.first + step as i64;
            // The placement reply: 1 for an absent line, 2 and the stored delta.
            let reply = a.coverage.get(&line).map_or([1, 0], |&d| [2, d]);
            let explicit = repeat.track(line, fixed, None);
            out.extend([1, line]);
            match Track::new(line, (repeat.count(fixed.len()), explicit), &a.implicit, basis, tree.calc_table()) {
                Ok((t, cyclic)) => {
                    out.extend(track_words(&t));
                    out.extend(reply);
                    out.extend([cyclic as i64, 0]);
                }
                Err(_) => {
                    out.extend([0; 14]);
                    out.extend(reply);
                    out.extend([0, 1]);
                }
            }
        } else {
            out.push(0);
        }
        let progress = s.step(&ctx, 0, a.items, &repeat, Some(&a.coverage), #[cfg(debug_assertions)] &mut Budget::new(1));
        let (tag, payload) = match progress {
            sizing::Progress::Refused(_) => (0, 0),
            sizing::Progress::Continue => (1, 0),
            sizing::Progress::Collect(i) => (2, i as i64),
            sizing::Progress::Done => (3, 0),
        };
        out.extend([tag, payload, s.inner.raw().into(), s.cyclic_percentages as i64]);
        match progress {
            sizing::Progress::Refused(_) => {
                out.push(8);
                return out;
            }
            sizing::Progress::Done => break,
            sizing::Progress::Continue => {}
            sizing::Progress::Collect(_) => {
                let (x, y, force, c) = a.offers[collects % a.offers.len()];
                collects += 1;
                let start = (x % n as u64) as usize;
                let span = match y % 64 {
                    0 => start..start,
                    1 => start..n + 1,
                    2 => start + 1..start,
                    _ => start..start + 1 + (y % (n - start) as u64) as usize,
                };
                let probe = catch_unwind(AssertUnwindSafe(|| (s.contribution_need(&span) as i64, s.intrinsic_or_flexible(&span) as i64)));
                let Ok((need, intrinsic)) = probe else {
                    out.extend([2, span.start as i64, span.end as i64, -1, -1, 8]);
                    return out;
                };
                out.extend([2, span.start as i64, span.end as i64, need, intrinsic]);
                if (need != 0 || force) && span.start <= span.end {
                    out.extend([3, span.start as i64, span.end as i64]);
                    out.extend(contribution_words(&c));
                    s.contribution(span, c);
                }
            }
        }
    }
    let span = s.track_span();
    out.extend([4, s.needs_definite_pass() as i64, 5, span.is_some() as i64]);
    out.extend(span.unwrap_or_default());
    for i in 0..n {
        for span in [i..i + 1, i..n] {
            let (start, size) = s.area(span.clone());
            out.extend([6, span.start as i64, span.end as i64, start, size.raw().into()]);
        }
    }
    let lines = (a.first - 2..=a.first + a.count + 2).chain([i64::MIN, i64::MAX]);
    for line in lines {
        for start in [false, true] {
            let v = s.positioned_edge(line, start);
            out.extend([7, line, start as i64, v.is_some() as i64, v.map_or(0, |v| v.raw().into())]);
        }
    }
    out.push(8);
    out
}

fn export(cases: &[String]) {
    let seed = 0x6a09e667f3bcc909;
    for case in cases {
        let (kind, id) = case.split_once(':').unwrap();
        let id: usize = id.parse().unwrap();
        let words = if kind == "finalize" {
            let mut rng = Rng(seed);
            let mut c = simple_input(&mut rng, 0);
            for i in 1..=id {
                c = simple_input(&mut rng, i);
            }
            export_simple(&c)
        } else {
            assert_eq!(kind, "axis");
            let mut rng = Rng(seed ^ 0xbb67ae8584caa73b);
            let mut a = axis_input(&mut rng, 0);
            for i in 1..=id {
                a = axis_input(&mut rng, i);
            }
            export_axis(&a)
        };
        let text: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        println!("{case}\t{}", text.join(" "));
    }
}

pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("export") {
        return export(&args[1..]);
    }
    std::panic::set_hook(Box::new(|_| {}));
    let seed = 0x6a09e667f3bcc909;
    // `axes` skips the finalizer sweep, so a changed K answer reaches the axes.
    let axes_only = std::env::args().nth(1).as_deref() == Some("axes");
    let n = simple_sweep(seed, if axes_only { 0 } else { 1_000_000 });
    let axes = 1_000_000;
    let ([collects, done, axis_panics, refused], saturated) = axis_sweep(seed ^ 0xbb67ae8584caa73b, axes);
    println!(
        "{{\"seed\":\"{seed:x}\",\"cases\":{},\"tracks\":{},\"max_weights\":{},\"min_weights\":{},\"frozen\":{},\"panics\":{},\"overflow_panics\":{},\"axes\":{axes},\"axis_collects\":{collects},\"axes_done\":{done},\"axes_with_saturated_factors\":{saturated},\"axis_panics\":{axis_panics},\"axis_refusals\":{refused}}}",
        n.cases, n.tracks, n.max_weights, n.min_weights, n.frozen, n.panics, n.overflow_panics
    );
}
