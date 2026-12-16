// Appended to an independent copy of navigation_phase.rs in the test workspace.
// The original test target remains byte-identical.
#[path = "navigation/wake_pair.rs"]
mod wake;
include!("navigation_private.inc");

#[test]
fn harvest_navigation() {
    use std::io::Write;
    let mut file = fs::File::create(std::env::var("NAV_ROWS").unwrap()).unwrap();
    let mut emit = |v: Value| writeln!(file, "{v}").unwrap();
    launch_vectors(&mut emit);
    let mut trace = |path: &Path, url: &str, events: Vec<Value>| {
        let states = oracle(path, url, &events);
        let plan = contract::compile_path(path).unwrap();
        let routes=plan.routes.iter().map(|r| json!({"tab":r.tab,"parent":r.parent.map(|p|p.0),"pattern":plan.str(r.pattern),"name":plan.str(r.name),"notfound":r.notfound})).collect::<Vec<_>>();
        emit(json!(["route", routes, url, events, states]));
    };
    let tabbed = source("oracle", "", false, false);
    for url in ["/", "/second", "/detail"] {
        trace(&tabbed, url, vec![]);
        for next in ["/", "/second", "/detail"] {
            if next != url {
                trace(&tabbed, url, vec![json!({"open":next})]);
            }
        }
    }
    trace(
        &tabbed,
        "/detail",
        vec![json!({"press":"Second"}), json!({"press":"First"})],
    );
    for (tabs, screens) in [(2, 1), (8, 1), (2, 8), (8, 8)] {
        let path = law_source(tabs, screens);
        let mut steps = vec![];
        for t in 0..tabs {
            let mut top = if t == 0 {
                "/".to_owned()
            } else {
                format!("/t{t}")
            };
            if t > 0 {
                steps.push(json!({"open":top}));
            }
            for d in 1..screens {
                top = format!("/t{t}/d{d}");
                steps.push(json!({"open":top}));
            }
            trace(&path, &top, vec![]);
        }
        steps.extend([json!({"press":"First"}), json!({"press":"Second"})]);
        trace(&path, "/", steps);
    }
    for (name, fill, cover, inner) in [
        ("plain", ["transparent"; 2], false, false),
        ("paint", ["#e7f1ff", "#29394d"], false, false),
        ("cover", ["transparent"; 2], true, false),
        ("both", ["#e7f1ff", "#29394d"], true, false),
        ("inner", ["#dbebff", "#372f61"], false, true),
        ("inner-cover", ["#dbebff", "#372f61"], true, true),
        ("golden", ["#ffe0aa", "#4d371a"], false, false),
    ] {
        let paint=format!("background-color=(painted ? \"light-dark(#f2cced,#31445d)\" : \"light-dark({},{})\") color=\"light-dark(#182533,#f7f4fa)\"",fill[0],fill[1]);
        let p = source_with(
            include_str!("navigation/painted_tabs.contract"),
            name,
            &paint,
            cover,
            inner,
        );
        trace(
            &p,
            "/",
            vec![
                json!({"press":"first inside"}),
                json!({"press":"first paint"}),
                json!({"press":"first inside"}),
                json!({"press":"Second"}),
            ],
        );
    }
    for (s, a, b) in [
        ("column", "column", "width=100"),
        ("row", "column", "width=100"),
        ("column\ncolumn", "column", "width=100"),
        ("λ🌲β", "🌲", "🌕"),
        ("aaa", "aa", ""),
        ("", "", "x"),
        ("x", "", "x"),
        (
            include_str!("navigation/tabbed.contract"),
            "column role=\"tabpanel\"",
            "navigationBack=\"back\"",
        ),
    ] {
        emit(json!(["attr", s, a, b, fixture_attributes(s, a, b)]));
    }
    for depth in [0, 1, 8, 24] {
        let bounds = [16 * depth + 16, 2 * depth, 8 * depth + 4, 6 * depth + 8];
        for bits in 0..16 {
            let values = std::array::from_fn(|i| bounds[i] + ((bits >> i) & 1));
            emit(json!([
                "work",
                depth,
                values,
                work_misses(values, depth as usize)
            ]));
        }
    }
    for series in [
        vec![],
        vec![0],
        vec![2, 3, 3, 7],
        vec![3, 1],
        vec![1, u64::MAX],
        vec![0, 1, 0],
    ] {
        let rows = series
            .iter()
            .map(|v| json!({"writes":v}))
            .collect::<Vec<_>>();
        emit(json!(["delta", series, deltas(&rows, "writes")]));
    }
    for style in [0, 1] {
        for c in 0..3 {
            for diff in [0, 1, 15, 16, 17, 19, 20, 21, 70, 71, 255] {
                let mut a = [0u8; 3];
                a[c] = diff;
                for (x, y) in [(a, [0; 3]), ([0; 3], a)] {
                    let answer = if style == 0 {
                        paint_capture::near(x, y)
                    } else {
                        backing::near(x, y)
                    };
                    emit(json!(["near", style, x, y, answer]));
                }
            }
        }
    }
    for (w, h, y, bar) in [
        (390., 844., 47., 44.),
        (320., 500., 0., 30.),
        (393., 852., 59., 96.),
    ] {
        let stack = json!({"navigationFrame":[0,0,w,h],"bar":[0,y,w,bar]});
        emit(json!(["margin", [w, h, y, bar], margin_points(&stack)]));
    }
    for fit in ["", "auto", "cover"] {
        for paint in [true,false] {
            viewport_source(fit, paint);
        }
    }
    for channels in [3, 4] {
        let mut pixels = vec![];
        for rgb in [
            [10, 20, 30],
            [80, 20, 30],
            [81, 20, 30],
            [10, 91, 30],
            [10, 20, 101],
            [0, 0, 0],
            [255; 3],
            [10, 20, 30],
            [10, 20, 30],
        ] {
            pixels.extend(rgb);
            if channels == 4 {
                pixels.push(255);
            }
        }
        let path = std::env::temp_dir().join("label.png");
        let mut enc = png::Encoder::new(fs::File::create(&path).unwrap(), 3, 3);
        enc.set_color(if channels == 3 {
            png::ColorType::Rgb
        } else {
            png::ColorType::Rgba
        });
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()
            .unwrap()
            .write_image_data(&pixels)
            .unwrap();
        for frame in [
            [0, 0, 3, 3],
            [1, 0, 2, 2],
            [0, 1, 1, 1],
            [2, 2, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 3, 1],
        ] {
            for shown in [true, false] {
                let mut state = json!({"labels":[{"frame":frame,"shown":shown}]});
                paint_capture::read_presented_pixels(&path, 1., &mut state);
                let label = &state["labels"][0];
                emit(json!([
                    "label",
                    channels,
                    pixels,
                    frame,
                    shown,
                    label["presentedRGB"],
                    label["presentedInk"]
                ]));
            }
        }
    }
    for bits in 0..32 {
        let mut row = json!({"walk":[
            {"labels":[{"shown":bits&1==0,"text":"Model: hello"}],"clockRevision":7,"quietWakeRevision":if bits&8==0 {7} else {9},"clockWakes":5},
            {"labels":[{"shown":bits&2==0,"text":"Model: CANCEL"}],"clockRevision":if bits&16==0 {8} else {7},"clockWakes":if bits&4==0 {7} else {4}}
        ]});
        for field in ["", "clockRevision", "clockWakes"] {
            if field != "" {
                row["walk"][0][field] = Value::Null;
            }
            let mut messages = vec![];
            wake::check_wake_pair(&row, &mut messages);
            let names: Vec<_> = messages
                .iter()
                .map(|m| m.split_once(": ").unwrap().0)
                .collect();
            emit(json!(["wake", row, names]));
        }
    }
}
