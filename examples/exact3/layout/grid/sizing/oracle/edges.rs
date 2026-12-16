// Build beside the original private grid modules and beside the adapter.
// These inputs include public states which Track::new would not construct.
use super::*;
use core::ops::Range;
use std::panic::{catch_unwind, AssertUnwindSafe};
use tracks::{Breadth, Contribution, Track};

// A caught panic prints as "panic", with Rust's message where the panic is an
// integer overflow: the adapter performs the same operation to raise it.
fn panic_text(e: Box<dyn std::any::Any + Send>) -> String {
    let text = e
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| e.downcast_ref::<String>().cloned())
        .unwrap_or_default();
    // The whole message: the adapter performs Rust's own overflowing
    // operation or index, so the text is Rust's.
    format!("panic {text}")
}

macro_rules! observed {
    ($method:ident, $expr:expr) => {{
        gd_sizing::reset();
        let value = $expr;
        gd_sizing::require(stringify!($method));
        value
    }};
}

fn fixed(n: i32) -> Track {
    let mut t = Track::collapsed();
    t.collapsed = false;
    t.min = Breadth::Fixed(unit(n.into()));
    t.max = t.min;
    t.base = unit(n.into());
    t.limit = Some(t.base);
    t
}

fn flex(n: i32, w: i128) -> Track {
    let mut t = fixed(n);
    t.min = Breadth::Auto;
    t.max = Breadth::Flex(w);
    t.limit = None;
    t
}

fn simple(
    id: &str,
    mut ts: Vec<Track>,
    gap: i32,
    basis: Option<i32>,
    lo: i32,
    hi: i32,
    align: ContentAlign,
) {
    let raw = LayoutUnit::from_raw;
    let size = observed!(
        finish,
        catch_unwind(AssertUnwindSafe(|| {
            sizing::finalize_simple_tracks(
                &mut ts,
                raw(gap),
                basis.map(raw),
                raw(lo),
                raw(hi),
                align,
            )
        }))
    );
    // The caller keeps its rows after a caught panic, so they are printed too.
    let out: Vec<_> = ts
        .iter()
        .map(|t| (t.base.raw(), t.start, t.fr_frozen, t.collapsed))
        .collect();
    match size {
        Ok(size) => println!("{id}\t{}\t{out:?}", size.raw()),
        Err(e) => println!("{id}\t{}\t{out:?}", panic_text(e)),
    }
}

fn frozen(n: i32, w: i128) -> Track {
    let mut t = flex(n, w);
    t.fr_frozen = true;
    t
}

// The audit's axis: 1fr columns from line 0, gap 7, definite basis 168,
// limits 0..MAX, Evenly. Coverage deltas, item count and the span sent at
// each collect vary. Every call is caught; the public state and queries are
// printed after the last one, also when it panicked.
fn audit_axis(id: &str, count: usize, coverage: &[(i64, i64)], items: usize, span: Range<usize>) {
    audit_axis_basis(id, count, coverage, items, span, Some(168));
}

fn audit_axis_basis(id: &str, count: usize, coverage: &[(i64, i64)], items: usize, span: Range<usize>, basis: Option<i32>) {
    let raw = LayoutUnit::from_raw;
    let mut tree = SimpleTree::default();
    let node = tree.insert(
        None,
        BoxStyle {
            display: Display::Grid,
            grid: GridStyle {
                columns: vec![GridTrackSize::Fr(1.); count],
                rows: vec![],
            },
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
    let map: BTreeMap<i64, i64> = coverage.iter().copied().collect();
    #[cfg(adapter)]
    let lent = &crate::lend::Placement(Some(&map));
    #[cfg(not(adapter))]
    let lent = Some(&map);
    let repeat = RepeatPlan::default();
    let end = count as i64;
    let mut s = AxisSizing::new(0..end, raw(7), basis.map(raw), [raw(0), LayoutUnit::MAX], false, ContentAlign::Evenly);
    s.fit_range = Some(0..end);
    let mut c = Contribution::default();
    c.minimum = raw(11);
    let mut calls = 0;
    let mut outcome = "limit".to_string();
    while calls < 200 {
        calls += 1;
        let progress = catch_unwind(AssertUnwindSafe(|| {
            s.step(&ctx, 0, items, &repeat, lent, #[cfg(debug_assertions)] &mut Budget::new(1))
        }));
        match progress {
            Err(e) => outcome = panic_text(e),
            Ok(Progress::Done) => outcome = "done".into(),
            Ok(Progress::Refused(e)) => outcome = format!("{e:?}"),
            Ok(Progress::Continue) => continue,
            Ok(Progress::Collect(_)) => {
                calls += 1;
                match catch_unwind(AssertUnwindSafe(|| s.contribution(span.clone(), c))) {
                    Ok(()) => continue,
                    Err(e) => outcome = format!("contribution {}", panic_text(e)),
                }
            }
        }
        break;
    }
    let caught = |f: &dyn Fn() -> String| catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(panic_text);
    let span = caught(&|| format!("{:?}", s.track_span()));
    let area = caught(&|| format!("{:?}", s.area(0..count)));
    let again = caught(&|| s.needs_definite_pass().to_string());
    let edges: Vec<_> = (0..=end + 1)
        .flat_map(|line| [false, true].map(|start| caught(&|| format!("{:?}", s.positioned_edge(line, start).map(|v| v.raw())))))
        .collect();
    println!(
        "audit\t{id}\t{calls}\t{outcome}\t{}\t{}\t{span}\t{area}\t{again}\t{}",
        s.inner.raw(),
        s.cyclic_percentages,
        edges.join(" ")
    );
}

fn axis(first: i64, gap: i32, basis: i32) {
    let mut tree = SimpleTree::default();
    let node = tree.insert(
        None,
        BoxStyle {
            display: Display::Grid,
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
    let raw = LayoutUnit::from_raw;
    let mut s = observed!(
        init,
        AxisSizing::new(
            first..first + 2,
            raw(gap),
            Some(raw(basis)),
            [raw(0), LayoutUnit::MAX],
            false,
            ContentAlign::Start
        )
    );
    let repeat = RepeatPlan::default();
    // No auto-fit coverage on this axis. The adapter borrows a placement.
    #[cfg(adapter)]
    let coverage = &crate::lend::Placement(None);
    #[cfg(not(adapter))]
    let coverage = None;
    let mut steps = 0;
    loop {
        steps += 1;
        assert!(steps < 100);
        match observed!(
            step,
            s.step(
                &ctx,
                0,
                1,
                &repeat,
                coverage,
                #[cfg(debug_assertions)]
                &mut Budget::new(1)
            )
        ) {
            Progress::Done => break,
            Progress::Continue => {}
            Progress::Collect(i) => {
                let span = 0..1;
                let need = observed!(need, s.contribution_need(&span));
                let intrinsic = observed!(intrinsic, s.intrinsic_or_flexible(&span));
                println!("collect\t{i}\t{need:?}\t{intrinsic}");
                observed!(contribute, s.contribution(span, Contribution::default()));
            }
            _ => panic!("unexpected refusal"),
        }
    }
    let area = observed!(area, s.area(0..2));
    let edges = observed!(edges, s.track_span());
    let again = observed!(another, s.needs_definite_pass());
    println!(
        "axis\t{first}\t{gap}\t{steps}\t{area:?}\t{edges:?}\t{again}\t{}",
        s.inner.raw()
    );
    for line in [
        i64::MIN,
        i64::MIN + 9,
        i64::MIN + 10,
        first - 1,
        first,
        first + 1,
        first + 2,
        first + 3,
        i64::MAX,
    ] {
        for start in [false, true] {
            let result = observed!(
                edge,
                catch_unwind(AssertUnwindSafe(|| s.positioned_edge(line, start)))
            );
            let reply = match result {
                Ok(Some(v)) => v.raw().to_string(),
                Ok(None) => "none".into(),
                Err(e) => panic_text(e),
            };
            println!("edge\t{first}\t{line}\t{start}\t{reply}");
        }
    }
}

pub fn run() {
    std::panic::set_hook(Box::new(|_| {}));
    use ContentAlign::*;
    let fr = 1i128 << 43;
    simple(
        "E01",
        (0..3).map(|_| flex(1, i128::MAX)).collect(),
        0,
        Some(100),
        0,
        i32::MAX,
        Start,
    );
    simple(
        "E03",
        vec![flex(5, i128::MIN), flex(0, fr)],
        0,
        Some(100),
        0,
        i32::MAX,
        Start,
    );
    simple(
        "E29",
        vec![flex(0, -2 * fr), flex(0, fr)],
        0,
        Some(10),
        0,
        i32::MAX,
        Start,
    );
    simple(
        "E30",
        vec![flex(0, -3 * fr), flex(2, fr)],
        0,
        Some(10),
        0,
        i32::MAX,
        Start,
    );
    simple(
        "F02",
        vec![fixed(10), Track::collapsed(), fixed(20)],
        15,
        Some(100),
        0,
        i32::MAX,
        Between,
    );
    simple(
        "F03",
        vec![flex(-100, -fr)],
        0,
        Some(10),
        0,
        i32::MAX,
        Start,
    );
    simple(
        "mixed",
        vec![flex(-100, -fr), flex(0, 2 * fr)],
        0,
        Some(10),
        0,
        i32::MAX,
        Start,
    );
    simple(
        "negative-freeze",
        vec![flex(5, -fr), flex(0, 2 * fr)],
        0,
        Some(10),
        0,
        i32::MAX,
        Start,
    );
    simple("zero", vec![flex(-100, 0)], 0, Some(10), 0, i32::MAX, Start);
    simple(
        "wide",
        vec![flex(0, 1i128 << 100), flex(0, 1)],
        0,
        Some(35),
        0,
        i32::MAX,
        Start,
    );
    for a in [Start, End, Center, Between, Around, Evenly, Stretch] {
        simple("empty", vec![], 0, None, 500, 100, a);
        simple(
            "collapsed",
            vec![Track::collapsed(), fixed(2), Track::collapsed()],
            3,
            None,
            0,
            i32::MAX,
            a,
        );
        simple("inverted", vec![fixed(2)], 0, Some(9), 500, 100, a);
    }
    // F2 and F3: an overflowing comparison after the frozen flags are cleared.
    simple("F2", vec![frozen(2, i128::MAX), frozen(3, fr)], -3, Some(13), -99, i32::MAX, Around);
    simple("F2-low", vec![frozen(1, i128::MIN), frozen(3, fr)], 0, Some(1), 0, i32::MAX, End);
    simple(
        "M6",
        vec![frozen(1, 113427455640312821154458202477256070486), frozen(3, 0)],
        0,
        Some(6),
        0,
        i32::MAX,
        Start,
    );
    // F4: coverage deltas whose running sum leaves i64.
    for (a, b) in [(i64::MAX, 1), (i64::MIN, 0), (i64::MIN, -1), (i64::MAX, -i64::MAX), (-5, 5), (0, 0)] {
        audit_axis(&format!("F4 {a} {b}"), 2, &[(0, a), (1, b)], 0, 0..1);
    }
    // F5: empty contribution spans, including one at the end line, and item
    // counts beyond u32.
    for span in [0..0, 1..1, 2..2, 0..2] {
        audit_axis(&format!("F5 {span:?}"), 2, &[(0, 1), (2, -1)], 1, span);
    }
    // Reversed spans, which Rust files with length 0. Across flexible tracks
    // its spread subtracts in usize and scans past the end; an indefinite
    // axis also searches the reversed range until it indexes past the
    // tracks. Spans past the prefix rows panic on the index.
    for span in [1..0, 2..1, 2..0, 3..1, 0..3, 4..0] {
        audit_axis(&format!("reversed {span:?}"), 3, &[(0, 1)], 1, span.clone());
        audit_axis_basis(&format!("reversed indefinite {span:?}"), 3, &[(0, 1)], 1, span, None);
    }
    for items in [(1 << 32) - 1, 1 << 32, (1 << 32) + 1, usize::MAX] {
        audit_axis(&format!("F5 items {items}"), 0, &[], items, 0..0);
    }
    axis(10, 3, 100);
    axis(10, 44, 100);
    axis(-10, 3, 100);
    println!("skipped\t{}", gd_sizing::skipped());
}
