// Build beside the original private grid modules and beside the adapter.
// These inputs include public states which Track::new would not construct.
use super::*;
use std::panic::{catch_unwind, AssertUnwindSafe};
use tracks::{Breadth, Track};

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
    let Ok(size) = size else {
        println!("{id}\tpanic");
        return;
    };
    let out: Vec<_> = ts
        .iter()
        .map(|t| (t.base.raw(), t.start, t.fr_frozen, t.collapsed))
        .collect();
    println!("{id}\t{}\t{out:?}", size.raw());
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
                Err(_) => "panic".into(),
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
    axis(10, 3, 100);
    axis(10, 44, 100);
    axis(-10, 3, 100);
    println!("skipped\t{}", gd_sizing::skipped());
}
