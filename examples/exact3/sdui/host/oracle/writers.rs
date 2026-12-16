// Differential checks for the four public writers. The stock library and
// the K adapter receive the same typed values, including non-wire fields.
mod writers {
    use super::{chart_adapter, portable, projection, sample};
    use exact_core::{sub_arena::SubArenaId, SlotId};
    use exact_sdui_host::*;
    use exact_sdui_wire::{NodeKind, NumFmt, SeriesPoint};

    const CASES: usize = 1_000_000;
    const TEXT: [&str; 9] = [
        "",
        "\0\n|\r",
        "a\\b\"c",
        "π😀",
        "\u{7f}\u{2028}",
        "\t\u{1f}",
        "-0",
        "é",
        "text",
    ];

    fn scalar(i: usize, seed: &mut u64) -> f64 {
        match i % 16 {
            0 => 0.,
            1 => -0.,
            2 => f64::NAN,
            3 => f64::INFINITY,
            4 => f64::NEG_INFINITY,
            5 => f64::MAX,
            6 => f64::from_bits(1),
            7 => 1e-7,
            8 => 1e21,
            _ => f64::from_bits(sample(seed) as u64),
        }
    }

    // Retain the K spellings for the lifetime of the oracle process.
    // No Rust tag is substituted when the K table misses an entry.
    fn tags() -> Vec<(NodeKind, &'static str)> {
        let mut tags = Vec::new();
        for raw in 0..=u8::MAX {
            let mut out = [0; 32];
            let n = super::k::sh_tag(raw.into(), &mut out).unwrap() as usize;
            let role = super::k::sh_role(raw.into()).unwrap();
            if let Some(kind) = NodeKind::from_tag(raw) {
                assert_eq!(&out[..n], semantic_tag(kind).as_bytes(), "tag {raw}");
                assert_eq!(Some(role), role_for_kind(kind), "role {raw}");
                let name = String::from_utf8(out[..n].to_vec()).unwrap();
                tags.push((kind, &*Box::leak(name.into_boxed_str())));
            } else {
                assert_eq!((n, role), (0, 0), "invalid tag {raw}");
            }
        }
        println!("semantic tags and roles matched {} kinds across all byte tags", tags.len());
        tags
    }

    fn scenes() {
        let tags = tags();
        let mut eligibility = [0usize; 3];
        let mut seed = 0xa3de1a57;
        let mut counts = [0usize; 3];
        let mut json_cases = 0;
        let long = "é".repeat(35000) + "!";
        for i in 0..CASES {
            let start = seed;
            let r = sample(&mut seed);
            let fields = sample(&mut seed);
            let text = TEXT[r % TEXT.len()];
            let (kind, k_tag) = tags[r % tags.len()];
            let mut node = ProjectedNode {
                node_idx: r as u16,
                parent_idx: (fields & 1 != 0).then_some((r >> 16) as u16),
                slot_id: SlotId {
                    slot: r as u32,
                    generation: (r >> 32) as _,
                },
                kind,
                semantic_tag: semantic_tag(kind),
                style: if fields & 2 == 0 { 0 } else { fields as u32 },
                text: text.into(),
                label: (fields & 4 != 0).then(|| text.into()),
                value: (fields & 8 != 0).then(|| "v".into()),
                number_value: (fields & 16 != 0).then(|| scalar(i, &mut seed)),
                bool_value: (fields & 32 != 0).then_some(r & 1 != 0),
                placeholder: (fields & 64 != 0).then(|| "x".into()),
                aria_label: (fields & 128 != 0).then(|| text.into()),
                bound_cell: (fields & 256 != 0).then_some(fields as u16),
                min: (fields & 512 != 0).then(|| scalar(i + 3, &mut seed)),
                max: (fields & 1024 != 0).then(|| scalar(i + 7, &mut seed)),
                step: (fields & 2048 != 0).then(|| scalar(i + 10, &mut seed)),
                island: (fields & 4096 != 0).then(|| (text.into(), "slot".into())),
                chart: (fields & 8192 != 0).then_some(ProjectedChartSpec {
                    mark: r as u8,
                    series_idx: r as u16,
                    fmt: NumFmt::from_tag((r % 10) as u8).unwrap(),
                    series_hash: r as u64,
                }),
                chart_index: (fields & 16384 != 0).then_some(r as u32),
                action: match (fields >> 15) % 3 {
                    0 => ProjectedAction::None,
                    1 => ProjectedAction::ServerAction {
                        action_name: text.into(),
                    },
                    _ => ProjectedAction::Local {
                        assignment_count: r,
                        emit_action: (r & 1 == 0).then(|| text.into()),
                    },
                },
            };
            let mut profile = if r & 2 == 0 { "first_party" } else { "sandboxed" };
            let mut n = 1 + ((fields >> 20) % 3);
            match i % 65536 {
                0..=3 => {
                    node.action = ProjectedAction::Local {
                        assignment_count: 65534 + i % 65536,
                        emit_action: None,
                    };
                    n = 1;
                }
                4..=7 => {
                    node.text = match i % 65536 {
                        4 => "a".repeat(65534),
                        5 => "a".repeat(65535),
                        6 => "a".repeat(65536),
                        _ => long.clone(),
                    };
                    n = 1;
                }
                8..=11 => {
                    profile = if i % 65536 < 10 {
                        "sandboxed"
                    } else {
                        "first_party"
                    };
                    n = if profile == "sandboxed" { 512 } else { 4096 };
                    n += i & 1;
                }
                12 => n = 0,
                _ => (),
            }
            let mut sc = ProjectedScene {
                arena_id: SubArenaId(fields as u32),
                profile,
                skeleton_id: r as u64,
                revision: 8,
                nodes: vec![node; n],
            };
            for (index, v) in sc.nodes.iter_mut().enumerate().skip(1) {
                v.node_idx = u16::try_from(index).unwrap();
                v.text = format!("{index} {r}");
            }
            let mut prev = sc.clone();
            prev.revision = 7;
            let mut since = 7;
            if let Some(v) = sc.nodes.first_mut() {
                let old = &mut prev.nodes[0];
                match i % 16 {
                    0..=3 => since = 0,
                    4 => since = 8,
                    5 => old.slot_id.generation ^= 1,
                    6 => old.text.push('x'),
                    7 => old.node_idx ^= 1,
                    8 => prev.skeleton_id ^= 1,
                    9 => old.chart_index = Some(1),
                    10 => {
                        v.number_value = Some(f64::NAN);
                        old.number_value = v.number_value;
                    }
                    11 => {
                        v.number_value = Some(-0.);
                        v.min = None;
                        v.max = None;
                        v.step = None;
                        *old = v.clone();
                        old.number_value = Some(0.);
                    }
                    12 => old.label = Some(String::new()),
                    13 => old.style ^= 1,
                    _ => (),
                }
            }
            let prior = (i % 16 != 0).then_some(&prev);
            let rust = sc.to_json_bytes();
            let want = sc.to_prj1_bytes(prior, since);
            for v in &mut sc.nodes { v.semantic_tag = k_tag; }
            for v in &mut prev.nodes { v.semantic_tag = k_tag; }
            let prior = (i % 16 != 0).then_some(&prev);
            let (json, prj) = projection::written(&sc, prior, since);
            let retained = projection::retained(&sc, prior, since);
            assert_eq!(retained.0, rust, "history JSON {i} seed {start:#x}");
            assert_eq!(retained.1, want, "history PRJ1 {i} seed {start:#x}");
            if json != rust {
                let offset = json.iter().zip(&rust).take_while(|(a, b)| a == b).count();
                panic!("JSON case {i} seed {start:#x} offset {offset}: {sc:?}, Rust {rust:?}, K {json:?}");
            }
            json_cases += 1;
            if json_cases == CASES { println!("retained scene JSON + PRJ1 matched {json_cases} cases"); }
            if prj != want {
                panic!("PRJ1 case {i} seed {start:#x} since {since}: {sc:?}, old {prior:?}, Rust {want:?}, K {prj:?}");
            }
            match want {
                Ok(bytes) => counts[usize::from(bytes[5] - 1)] += 1,
                Err(_) => counts[2] += 1,
            }

            // Exercise every eligibility rule in isolation. Keep the original
            // output stream above, including independent IEEE delta checks.
            let mut previous = sc.clone();
            previous.revision = 6;
            let mut since = 6;
            let at = r % n.max(1);
            if n > 0 { previous.nodes[at].text.push('x'); }
            match i % 14 {
                0 => since = 5,
                1 => since = 7,
                2 => since = 8,
                3 => previous.arena_id.0 ^= 1,
                4 => previous.profile = if profile == "sandboxed" { "first_party" } else { "sandboxed" },
                5 => previous.skeleton_id ^= 1,
                6 => { previous.nodes.pop(); }
                7 if n > 0 => previous.nodes[at].node_idx ^= 1,
                8 if n > 0 => {
                    let p = &mut previous.nodes[at].parent_idx;
                    *p = if p.is_some() { None } else { Some(0) };
                }
                9..=10 if n > 0 => {
                    let (other, other_tag) = tags[(r % tags.len() + 1) % tags.len()];
                    previous.nodes[at].kind = other;
                    previous.nodes[at].semantic_tag = other_tag;
                }
                11 => { previous.revision = 0; since = 0; }
                _ => (),
            }
            let want = sc.to_prj1_bytes(Some(&previous), since);
            let got = projection::encode_previous(&sc, &previous, since);
            if got != want {
                panic!("eligibility case {i} seed {start:#x} since {since}: {sc:?}, old {previous:?}, Rust {want:?}, K {got:?}");
            }
            eligibility[want.map_or(2, |b| usize::from(b[5] - 1))] += 1;
        }
        assert!(eligibility.iter().all(|&n| n > 0));
        println!("PRJ1 eligibility {} full/delta/refused {eligibility:?}", eligibility.iter().sum::<usize>());
        assert!(counts.iter().all(|&n| n > 0));
        println!(
            "to_json_bytes {json_cases}, to_prj1_bytes {} seed 0xa3de1a57 full/delta/refused {counts:?}",
            counts.iter().sum::<usize>()
        );
    }

    fn hits() {
        let mut seed = 0x1860b17;
        let mut compared = 0;
        let special = [
            0.,
            -0.,
            0.005,
            0.015,
            0.025,
            0.125,
            0.375,
            -0.004,
            1e38,
            f32::MAX,
            f32::MIN_POSITIVE,
            f32::NAN,
            f32::NEG_INFINITY,
            2.675,
            16777217.,
            0.995,
            9.995,
        ];
        let mut targets = vec![];
        for i in 0..CASES {
            let start = seed;
            targets.clear();
            let n = if i % 256 == 0 {
                0
            } else {
                1 + sample(&mut seed) % 4
            };
            for j in 0..n {
                let r = sample(&mut seed);
                let x = if j == 0 {
                    special[i % special.len()]
                } else {
                    f32::from_bits(r as u32)
                };
                targets.push(ChartHitTarget {
                    x,
                    y: f32::from_bits((r >> 32) as u32),
                    point_idx: if j == 0 { u32::MAX } else { r as u32 },
                    series_idx: (r >> 16) as u32,
                    raw_x: x.into(),
                    raw_y: 0.,
                    label: TEXT[r % TEXT.len()].into(),
                });
            }
            let want = encode_hit_targets_wire(&targets);
            let got = chart_adapter::encode_hit_targets_wire(&targets);
            assert_eq!(got, want, "hit case {i} seed {start:#x} input {targets:?}");
            compared += 1;
        }
        println!("encode_hit_targets_wire {compared} seed 0x1860b17");
    }

    fn eq32(a: f32, b: f32) -> bool {
        a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
    }
    fn eq64(a: f64, b: f64) -> bool {
        a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
    }

    // Portable pie values and the stock host have different nominal types.
    // Check every output field, including coordinates omitted from the wire.
    macro_rules! same_chart {
        ($actual:expr,$expected:expr) => {
            match ($actual, $expected) {
                (Err(x), Err(y)) => x == y,
                (Ok(x), Ok(y)) => {
                    x.mark as u8 == y.mark as u8
                        && x.wire == y.wire
                        && x.wire_b64 == y.wire_b64
                        && x.flags == y.flags
                        && x.fill_role == y.fill_role
                        && x.stroke_role == y.stroke_role
                        && x.grad_top == y.grad_top
                        && x.grad_bottom == y.grad_bottom
                        && eq32(x.x_min, y.x_min)
                        && eq32(x.x_max, y.x_max)
                        && eq32(x.y_min, y.y_min)
                        && eq32(x.y_max, y.y_max)
                        && x.hit_targets_wire == y.hit_targets_wire
                        && x.x_ticks == y.x_ticks
                        && x.y_ticks == y.y_ticks
                        && x.legend == y.legend
                        && x.hit_targets.len() == y.hit_targets.len()
                        && x.hit_targets.iter().zip(&y.hit_targets).all(|(a, b)| {
                            eq32(a.x, b.x)
                                && eq32(a.y, b.y)
                                && eq64(a.raw_x, b.raw_x)
                                && eq64(a.raw_y, b.raw_y)
                                && a.series_idx == b.series_idx
                                && a.point_idx == b.point_idx
                                && a.label == b.label
                        })
                }
                _ => false,
            }
        };
    }

    fn audit_charts() {
        let probe = include_str!(concat!(env!("SH_ABI"), "/../zeros.txt"));
        let mut pairs = 0;
        for line in probe.lines() {
            let fields: Vec<_> = line.split_whitespace()
                .map(|s| f64::from_bits(s.parse().unwrap())).collect();
            let points = [fields[0], fields[1]].map(|v| SeriesPoint { x: v, y: v });
            let got = chart_adapter::lower_chart(ChartMark::Line, 0, "revenue", &points, NumFmt::Usd, 300., 150.).unwrap();
            let expected = [fields[2],fields[3]].map(|v| (v as f32).to_bits());
            assert_eq!([got.x_min.to_bits(),got.x_max.to_bits()], expected);
            assert_eq!([got.y_min.to_bits(),got.y_max.to_bits()], expected);
            pairs += 1;
        }
        assert_eq!(pairs,4);
        use ChartMark::*;
        let cases: [(ChartMark, &[(f64, f64)]); 14] = [
            (Line, &[(-0.,1.), (0.,2.)]),
            (Line, &[(0.,1.), (-0.,2.)]),
            (Bar, &[(1.,-0.)]),
            (Area, &[(-0.,-0.)]),
            (Area, &[(1.,0.), (2.,-0.)]),
            (Scatter, &[(0.,0.), (-0.,-0.)]),
            (Sparkline, &[(-0.,5.), (0.,5.)]),
            (Line, &[(-0.,-0.), (-0.,-0.)]),
            (Scatter, &[(-f64::MAX,1.), (f64::MAX,2.)]),
            (Line, &[(0.,1.), (5e-13,2.)]),
            (Bar, &[(1.,-1e300), (2.,1e300)]),
            (Pie, &[(1.,0.), (2.,-0.)]),
            (Pie, &[(1.,f64::MIN_POSITIVE), (2.,f64::from_bits(1))]),
            (Sparkline, &[(0.,-0.)]),
        ];
        for (i,(mark,coords)) in cases.into_iter().enumerate() {
            let pts:Vec<_>=coords.iter().map(|&(x,y)|SeriesPoint{x,y}).collect();
            let stock=lower_chart(mark,0,"revenue",&pts,NumFmt::Usd,300.,150.);
            let got=chart_adapter::lower_chart(mark,0,"revenue",&pts,NumFmt::Usd,300.,150.);
            assert!(same_chart!(&got,&stock), "A{} Rust {stock:?}, K {got:?}", i+1);
            if i==8 { assert_eq!(got.unwrap_err(),"runtime vector rejected: non-finite float"); }
            else { assert!(got.is_ok()); }
        }
        let targets:Vec<_>=[-0.,0.,0.,f32::MAX].into_iter().enumerate()
            .map(|(i,x)|ChartHitTarget{x,y:0.,series_idx:0,point_idx:i as _,raw_x:0.,raw_y:0.,label:String::new()}).collect();
        for pointer in [-0.,0.,f32::MIN_POSITIVE,-f32::from_bits(1),f32::MAX,f32::NEG_INFINITY,1e38,3.4e38] {
            assert_eq!(chart_adapter::scrub_nearest(&targets,pointer),scrub_nearest(&targets,pointer));
        }
        println!("rustc -O zero pairs {pairs}, stock charts A1-A14, scrub S1-S8");
    }

    fn charts() {
        audit_charts();
        let mut seed = 0xc1c2c5;
        let mut accepted = [0usize; 6];
        let mut refused = [0usize; 6];
        let mut platform_diffs = 0;
        let long = "s".repeat(65535);
        let mut points = vec![];
        for i in 0..CASES {
            let start = seed;
            let r = sample(&mut seed);
            let tag = i % 6;
            let mark = ChartMark::from_u8(tag as u8).unwrap();
            let mut fmt = NumFmt::from_tag((r % 10) as u8).unwrap();
            let mut series = r as u16;
            let mut name = TEXT[r % TEXT.len()];
            let mut w = 1. + ((r >> 16) % 500) as f32;
            let mut h = 1. + ((r >> 32) % 300) as f32;
            let mut n = 1 + sample(&mut seed) % 6;
            let case = (i / 6) % 256;
            match case {
                0..=2 => {
                    n = 2;
                    w = 300.;
                    h = 150.;
                    name = "s";
                    series = 3;
                    fmt = if tag == 1 { NumFmt::Fixed2 } else { NumFmt::Plain };
                }
                3 => n = 0,
                4 => n = 121,
                5 => n = 120,
                6 => w = 100000.,
                7 => w = 100000.01,
                8 => w = -0.,
                9 => h = f32::INFINITY,
                10 => h = f32::from_bits(1),
                11 => {
                    w = 16.;
                    h = 16.;
                }
                12 => {
                    w = f32::NAN;
                    n = 0;
                }
                13..=17 => n = 2,
                _ => (),
            }
            // The label suffix for two points occupies 17 bytes.
            if (3..=5).contains(&(i / 6)) {
                n = 2;
                name = &long[..65518 + i / 6 - 3];
            }
            points.clear();
            for j in 0..n {
                let a = sample(&mut seed);
                let b = sample(&mut seed);
                let (x, y) = match case {
                    0 if tag == 1 => (1. + j as f64, if j == 0 { 0. } else { -0. }),
                    0 => (if j == 0 { 0. } else { -0. }, 1. + j as f64),
                    1 => (if j == 0 { -0. } else { 0. }, if j == 0 { -0. } else { 0. }),
                    2 => (-0., -0.),
                    13 => (f64::MAX, f64::MAX),
                    14 => (if j == 0 { f64::MIN } else { f64::MAX }, 1.),
                    15 => (0., j as f64 * 1e-13),
                    16 => (j as f64, f64::NAN),
                    17 => (j as f64, f64::INFINITY),
                    18..=23 => (f64::from_bits(a as u64), f64::from_bits(b as u64)),
                    24..=30 => (1., -((b % 100) as f64)),
                    _ => (
                        ((a % 10000) as f64 - 5000.) / 37.,
                        ((b % 10000) as f64 - 3000.) / 71.,
                    ),
                };
                points.push(SeriesPoint { x, y });
            }
            let got = chart_adapter::lower_chart(mark, series, name, &points, fmt, w, h);
            let stock = lower_chart(mark, series, name, &points, fmt, w, h);
            let stock_match = same_chart!(&got, &stock);
            if tag == 4 {
                let want = portable::lower_chart(portable::ChartMark::Pie, series, name, &points, fmt, w, h);
                if !same_chart!(&got, &want) {
                    panic!("pie {i} seed {start:#x} series {series} {fmt:?} {w}x{h} {points:?} {name:?} Rust {want:?}, K {got:?}");
                }
                platform_diffs += usize::from(!stock_match);
            } else if !stock_match {
                panic!("chart {i} seed {start:#x} {mark:?} series {series} {fmt:?} {w}x{h} {points:?} {name:?} Rust {stock:?}, K {got:?}");
            }
            if got.is_ok() {
                accepted[tag] += 1;
            } else {
                refused[tag] += 1;
            }
        }
        assert!(accepted.iter().chain(&refused).all(|&n| n > 0));
        let total = accepted.iter().chain(&refused).sum::<usize>();
        println!("lower_chart {total} seed 0xc1c2c5 by mark ok {accepted:?}, refused {refused:?}, platform pie differences {platform_diffs}");
    }

    fn scrub_edge() {
        let targets = [0., f32::NAN].map(|x| ChartHitTarget {
            x,
            y: 0.,
            point_idx: u32::from(x.is_nan()),
            series_idx: 0,
            raw_x: x.into(),
            raw_y: 0.,
            label: String::new(),
        });
        let project = |v: Option<&ChartHitTarget>| v.map(|t| t.point_idx);
        assert_eq!(
            project(chart_adapter::scrub_nearest(&targets, 0.)),
            project(scrub_nearest(&targets, 0.)),
            "scrub [0,NaN] at 0"
        );
    }

    pub fn compare_outputs() {
        scrub_edge();
        scenes();
        hits();
        charts();
    }
}
