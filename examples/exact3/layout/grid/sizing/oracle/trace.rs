// Compiled beside a byte-for-byte copy of the crate modules to access
// pub(crate) types. The solver fixture harness links the original crate.
use super::*;
use tracks::{Breadth, Track};
use GridTrackSize as G;

fn tag(x: Breadth) -> (i64, i64) {
    match x {
        Breadth::Fixed(x) => (0, x.raw() as i64),
        Breadth::Auto => (1, 0),
        Breadth::MinContent => (2, 0),
        Breadth::MaxContent => (3, 0),
        Breadth::Fit(x) => (4, x.raw() as i64),
        Breadth::Flex(w) => (5, w as i64),
    }
}

fn px(raw: i32) -> G {
    G::Length(LengthValue::Px(raw as f32 / 64.))
}
fn pair(a: G, b: G) -> G {
    G::MinMax(Box::new((a, b)))
}
fn factor(min: i32, f: f32) -> G {
    pair(px(min), G::Fr(f))
}

fn row(
    id: usize,
    columns: Vec<G>,
    gap: i32,
    basis: Option<i32>,
    limits: [i32; 2],
    min: bool,
    align: ContentAlign,
    ratio: bool,
    fit: bool,
    seed: &mut u32,
) {
    let n = columns.len();
    let mut random = |top: u32| {
        *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (*seed >> 8) % top
    };
    let mut tree = SimpleTree::default();
    let node = tree.insert(
        None,
        BoxStyle {
            display: Display::Grid,
            grid: GridStyle {
                columns,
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
    let unit = LayoutUnit::from_raw;
    let item_count = if id >= 56 {
        2
    } else if n == 0 {
        0
    } else {
        n * 2 + 4
    };
    let mut v = vec![
        n as i64,
        gap as i64,
        basis.is_some() as i64,
        basis.unwrap_or_default() as i64,
        limits[0] as i64,
        limits[1] as i64,
        min as i64,
        align as i64,
        ratio as i64,
        fit as i64,
        item_count as i64,
    ];
    let repeat = RepeatPlan::default();
    let mut coverage = BTreeMap::new();
    if fit {
        coverage.extend([(0, 1), (1, -1), (2, 1)]);
    }
    let gap = unit(gap);
    let basis = basis.map(unit);
    let limits = limits.map(unit);
    let mut s = AxisSizing::new(0..n as i64, gap, basis, limits, min, align);
    s.ratio_minimum = ratio;
    s.fit_range = fit.then_some(0..n as i64);
    let mut simple = vec![];
    let mut invalid = false;
    for (i, col) in tree.style(node).grid.columns.iter().enumerate() {
        let delta = coverage.get(&(i as i64)).copied().unwrap_or_default();
        match Track::new(i as i64, (n, Some(col)), &[], basis, tree.calc_table()) {
            Ok((t, cyclic)) => {
                let (a, b) = tag(t.min);
                let (c, d) = tag(t.max);
                v.extend([
                    a,
                    b,
                    c,
                    d,
                    t.base.raw() as i64,
                    t.limit.is_some() as i64,
                    t.limit.unwrap_or_default().raw() as i64,
                    cyclic as i64,
                    delta,
                    0,
                ]);
                simple.push(t);
            }
            Err(_) => {
                invalid = true;
                v.extend([0, 0, 0, 0, 0, 0, 0, 0, delta, 1]);
            }
        }
    }
    let mut steps = 0;
    loop {
        steps += 1;
        assert!(steps < 10000);
        let mut budget = Budget::new(1);
        #[cfg(adapter)]
        let lent = crate::lend::Placement(Some(&coverage));
        #[cfg(adapter)]
        let progress = s.step(&ctx, 0, item_count, &repeat, &lent, &mut budget);
        #[cfg(not(adapter))]
        let progress = s.step(&ctx, 0, item_count, &repeat, Some(&coverage), &mut budget);
        let cost = budget.layout_work.grid_limit_tracks;
        match progress {
            Progress::Refused(LayoutRefusal::InvalidLength(_)) => {
                assert!(invalid);
                v.push(0);
                break;
            }
            Progress::Refused(e) => panic!("{e:?}"),
            Progress::Done => {
                v.push(3);
                break;
            }
            Progress::Continue => v.push(1 + 4 * i64::from(cost)),
            Progress::Collect(i) => {
                v.push(2 + 8 * i as i64);
                let start = if id >= 56 {
                    0
                } else if i < n * 2 {
                    i % n
                } else {
                    random(n as u32) as usize
                };
                let len = if id >= 56 {
                    n - i.min(n - 2)
                } else if i < n * 2 {
                    1
                } else {
                    1 + random((n - start) as u32) as usize
                };
                let range = start..start + len;
                let need = s.contribution_need(&range);
                let intrinsic = s.intrinsic_or_flexible(&range);
                v.extend([
                    start as i64,
                    (start + len) as i64,
                    need as i64,
                    intrinsic as i64,
                ]);
                let baseline = len == 1 && (id % 3 == 0 || random(5) == 0);
                let last = if id % 3 == 0 {
                    id % 2 == 0
                } else {
                    random(2) == 1
                };
                let a = random(35) as i32;
                let b = random(35) as i32;
                let c = Contribution {
                    baseline: baseline.then_some((last, [unit(a), unit(b)])),
                    specified_size: random(2) == 1,
                    cap_automatic_minimum: random(2) == 0,
                    minimum: unit(random(120) as i32),
                    authored_minimum: unit(random(12) as i32),
                    explicit_minimum: unit(random(50) as i32),
                    min_content: unit(random(180) as i32),
                    max_content: unit(180 + random(700) as i32),
                    fixed_max: None,
                };
                v.extend([
                    baseline as i64,
                    last as i64,
                    a as i64,
                    b as i64,
                    c.specified_size as i64,
                    c.cap_automatic_minimum as i64,
                    c.minimum.raw() as i64,
                    c.authored_minimum.raw() as i64,
                    c.explicit_minimum.raw() as i64,
                    c.min_content.raw() as i64,
                    c.max_content.raw() as i64,
                ]);
                if need != sizing::ContributionNeed::None {
                    s.contribution(range, c);
                }
            }
        }
    }
    if !invalid {
        let span = s.track_span();
        v.extend([
            s.inner.raw() as i64,
            s.cyclic_percentages as i64,
            s.needs_definite_pass() as i64,
            span.is_some() as i64,
        ]);
        v.extend(span.unwrap_or_default());
        for i in 0..n {
            let (start, size) = s.area(i..n);
            #[cfg(adapter)]
            v.extend(s.snapshot(i));
            #[cfg(not(adapter))]
            {
                let t = &s.tracks[i];
                v.extend([
                    t.base.raw() as i64,
                    t.start,
                    t.fr_frozen as i64,
                    t.limit.is_some() as i64,
                    t.limit.unwrap_or_default().raw() as i64,
                    t.collapsed as i64,
                ]);
            }
            v.extend([start, size.raw() as i64]);
        }
        for line in -1..=n as i64 + 1 {
            for start in [false, true] {
                v.push(
                    s.positioned_edge(line, start)
                        .map_or(i64::MIN, |x| x.raw() as i64),
                );
            }
        }
        let inner =
            sizing::finalize_simple_tracks(&mut simple, gap, basis, limits[0], limits[1], align);
        v.push(inner.raw() as i64);
        for t in simple {
            v.extend([t.base.raw() as i64, t.start, t.fr_frozen as i64]);
        }
    }
    println!("{id}\t{steps}\t{v:?}");
}

pub fn traces() {
    use ContentAlign::*;
    let choices = [Start, End, Center, Between, Around, Evenly, Stretch];
    let mut seed = 0x938a013u32;
    for id in 0..64 {
        let mut basis = Some(453);
        let mut limits = [0, i32::MAX];
        let mut gap = 3;
        let mut min = false;
        let mut ratio = false;
        let mut fit = false;
        let tracks = match id {
            0..=6 => vec![px(22), px(70), px(15)],
            7 => vec![],
            8 => {
                fit = true;
                vec![G::Auto, G::Fr(f32::NAN), G::Auto]
            }
            9 => {
                basis = Some(10);
                vec![px(50), px(64)]
            }
            10 => {
                basis = None;
                fit = true;
                vec![px(9), G::Length(LengthValue::Percent(0.5)), px(4)]
            }
            11 => {
                basis = None;
                vec![G::Length(LengthValue::Percent(0.25)), G::Auto]
            }
            12 => {
                basis = None;
                vec![
                    G::Auto,
                    G::MinContent,
                    G::MaxContent,
                    G::FitContent(LengthValue::Px(1.0)),
                ]
            }
            13 => {
                basis = None;
                vec![G::Fr(0.1), G::Fr(0.2), G::Fr(0.0), G::Auto]
            }
            14 => {
                basis = Some(93);
                vec![factor(0, 1048576.), factor(50, 1048576.), factor(1, 0.125)]
            }
            15 => {
                ratio = true;
                basis = Some(5);
                vec![px(300), px(24)]
            }
            16 => {
                basis = None;
                min = true;
                vec![G::Fr(1.), G::MinContent, G::MaxContent]
            }
            17 => {
                basis = None;
                limits = [700, 750];
                vec![px(9)]
            }
            18 => vec![
                pair(px(20), px(21)),
                pair(px(1), px(1000)),
                pair(px(10), px(700)),
            ],
            19 => {
                gap = i32::MAX;
                basis = None;
                vec![px(2000000000), px(2000000000), px(9)]
            }
            20 => {
                fit = true;
                vec![px(13), px(45), px(17)]
            }
            21 => {
                basis = None;
                vec![pair(G::Auto, px(23)), pair(G::Auto, px(12))]
            }
            22 => {
                basis = Some(20);
                vec![factor(15, 1.), factor(6, 1.), factor(0, 1.)]
            }
            23 => {
                basis = None;
                vec![
                    factor(3, 1048576.),
                    factor(9, 1048576.),
                    factor(10, 1048576.),
                ]
            }
            24 => {
                basis = Some(3001);
                vec![G::Auto, G::Auto, G::Auto]
            }
            25 => {
                basis = Some(43);
                vec![factor(31, 1.), factor(14, 1.), factor(4, 1.)]
            }
            26 => {
                basis = Some(10);
                vec![factor(10, 1.), px(10)]
            }
            27 => {
                basis = Some(13);
                vec![factor(20, 1.)]
            }
            56 => vec![G::MinContent, G::MaxContent, G::MinContent],
            57 => {
                basis = None;
                vec![G::FitContent(LengthValue::Px(0.5)), G::Auto, G::MaxContent]
            }
            58 => {
                basis = None;
                vec![G::Fr(0.125), G::Fr(0.25), G::Fr(0.0625)]
            }
            59 => {
                basis = None;
                vec![pair(G::Auto, px(25)), pair(G::Auto, px(11)), px(7)]
            }
            60 => {
                basis = Some(300);
                vec![G::Auto, G::Auto, G::Auto]
            }
            61 => {
                basis = None;
                vec![factor(3, 0.125), factor(0, 0.25)]
            }
            62 => {
                basis = Some(900);
                vec![G::Fr(0.0), G::Fr(0.0)]
            }
            63 => {
                gap = 0;
                basis = Some(51);
                vec![factor(10, 1.), factor(6, 1.), factor(0, 1.)]
            }
            _ => {
                if id % 2 == 0 {
                    basis = None;
                }
                min = id % 4 == 0;
                ratio = id % 5 == 1;
                fit = id % 7 == 1;
                limits = [15, 600];
                (0..2 + id % 5)
                    .map(|_| {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        match (seed >> 16) % 10 {
                            0 => G::MinContent,
                            1 => G::MaxContent,
                            2 => G::Auto,
                            3 => G::Fr(0.2),
                            4 => pair(G::Auto, px(80)),
                            5 => pair(G::MaxContent, G::Auto),
                            6 => pair(px(18), px(180)),
                            7 => G::FitContent(LengthValue::Px(2.)),
                            8 => G::Fr(2.),
                            _ => factor(35, 0.0),
                        }
                    })
                    .collect()
            }
        };
        row(
            id,
            tracks,
            gap,
            basis,
            limits,
            min,
            if id == 24 { Stretch } else { choices[id % 7] },
            ratio,
            fit,
            &mut seed,
        );
    }
}
