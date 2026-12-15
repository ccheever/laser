fn record_cases() {
    let input = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases.txt"));
    let mut calls = vec![];
    for raw in input.lines().chain(std::iter::once("## end")) {
        let line = raw.trim();
        if line.starts_with("## ") {
            if !calls.is_empty() {
                record_case(&calls, false);
                calls.clear();
            }
            continue;
        }
        if line.is_empty() || line.starts_with('#') || line.starts_with('?') {
            continue;
        }
        let stmt = line.rsplit_once(" ! ").map_or(line, |(c, _)| c.trim());
        if stmt.contains("new Path2D(") { continue; }
        let name = stmt.split([' ', '(']).next().unwrap();
        let op = match name {
            "save" => 1,
            "restore" => 2,
            "reset" => 3,
            "setTransform" => 4,
            "lineWidth" => 14,
            "miterLimit" => 17,
            "setLineDash" => 18,
            "lineDashOffset" => 19,
            "globalAlpha" => 20,
            "shadowBlur" => 23,
            "beginPath" => 40,
            "moveTo" => 41,
            "lineTo" => 42,
            "quadraticCurveTo" => 43,
            "bezierCurveTo" => 44,
            "closePath" => 45,
            "fill" => 50,
            "stroke" => 51,
            "clip" => 52,
            "fillRect" => 53,
            "strokeRect" => 54,
            "clearRect" => 55,
            "rect" => 90,
            "translate" => 91,
            "scale" => 92,
            "transform" => 93,
            "resetTransform" => 94,
            _ => continue,
        };
        let (_, mut v) = if let Some((name, value)) = stmt.split_once(" = ") {
            (name, vec![parse_value(value).0])
        } else if let Some((name, rest)) = stmt.split_once('(') {
            (name, args(rest.strip_suffix(')').unwrap()))
        } else {
            continue;
        };
        if op == 18 {
            let V::L(a) = v.pop().unwrap() else {
                unreachable!()
            };
            v = a
        }
        if op == 50 || op == 52 {
            v = vec![V::N(if matches!(v.first(),Some(V::S(s)) if s=="evenodd") {
                1.
            } else {
                0.
            })]
        }
        calls.push((op, v.iter().map(n).collect()));
    }
    let mut seed = 12345u32;
    for i in 0..36 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = (seed as i32 as f64) / 1e8;
        let mut seq = vec![
            (18, vec![1., 2., 3.]),
            (1, vec![]),
            (91, vec![x, 0.]),
            (92, vec![2., -1.]),
        ];
        if i % 3 == 0 {
            seq.push((93, vec![1., 0., x, 1., 0., 4.]));
        }
        if i % 4 == 0 {
            seq.push((4, vec![0.; 6]));
        }
        if i % 2 == 0 {
            seq.push((2, vec![]));
        }
        if i % 5 == 0 {
            seq.push((94, vec![]));
        }
        let mut path = vec![];
        for j in 0..(1 + i % 8) {
            let op = [90, 41, 42, 43, 44, 45][(i + j) % 6];
            let count = match op {
                41 | 42 => 2,
                43 | 90 => 4,
                44 => 6,
                _ => 0,
            };
            path.push((op, vec![x, 1., 2., 3., 4., x][..count].to_vec()));
        }
        seq.extend(path);
        seq.push((51, vec![]));
        record_case(&seq, false);
        record_case(&seq, true);
    }
}
fn record_case(calls: &[(u8, Vec<f64>)], detached: bool) {
    use exact_canvas::Path2d;
    let ctx = Context2d::new();
    let path = Path2d::new();
    let mut data = vec![detached as u8];
    for (op, a) in calls {
        data.extend([*op, a.len() as u8]);
        data.extend(doubles(a));
        macro_rules! path_call{($f:ident,$($i:expr),*)=>{if detached{path.$f($(a[$i]),*)}else{ctx.$f($(a[$i]),*)}}}
        match *op {
            1 => ctx.save(),
            2 => ctx.restore(),
            3 => ctx.reset(),
            4 => ctx
                .set_transform(a[0], a[1], a[2], a[3], a[4], a[5])
                .unwrap(),
            14 => ctx.set_line_width(a[0]),
            17 => ctx.set_miter_limit(a[0]),
            18 => ctx.set_line_dash(a).unwrap(),
            19 => ctx.set_line_dash_offset(a[0]),
            20 => ctx.set_global_alpha(a[0]),
            23 => ctx.set_shadow_blur(a[0]),
            40 => ctx.begin_path(),
            41 => path_call!(move_to, 0, 1),
            42 => path_call!(line_to, 0, 1),
            43 => path_call!(quadratic_curve_to, 0, 1, 2, 3),
            44 => path_call!(bezier_curve_to, 0, 1, 2, 3, 4, 5),
            45 => path_call!(close_path,),
            50 | 52 => {
                let rule = if a[0] == 1. {
                    CanvasWindingRule::Evenodd
                } else {
                    CanvasWindingRule::Nonzero
                };
                if *op == 50 {
                    ctx.fill_with_canvas_winding_rule(rule)
                } else {
                    ctx.clip_with_canvas_winding_rule(rule)
                }
            }
            51 => {
                if detached {
                    ctx.stroke_with_path(&path)
                } else {
                    ctx.stroke()
                }
            }
            53 => ctx.fill_rect(a[0], a[1], a[2], a[3]),
            54 => ctx.stroke_rect(a[0], a[1], a[2], a[3]),
            55 => ctx.clear_rect(a[0], a[1], a[2], a[3]),
            90 => path_call!(rect, 0, 1, 2, 3),
            91 => ctx.translate(a[0], a[1]).unwrap(),
            92 => ctx.scale(a[0], a[1]).unwrap(),
            93 => ctx.transform(a[0], a[1], a[2], a[3], a[4], a[5]).unwrap(),
            94 => ctx.reset_transform().unwrap(),
            _ => unreachable!(),
        }
    }
    emit("context", &data, &ctx.take_lists().concat());
}
