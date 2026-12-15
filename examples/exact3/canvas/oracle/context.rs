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
        data.extend([*op, u8::try_from(a.len()).expect("length exceeds u8")]);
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

fn detached_paths() {
    for (op,a) in [
        (41,vec![1.,2.]),
        (42,vec![3.,4.]),
        (43,vec![3.,4.,6.,5.]),
        (44,vec![1.,2.,3.,4.,5.,6.]),
        (45,vec![]),
        (90,vec![5.,0.,-4.,9.]),
        (95,vec![0.,0.,10.,10.,0.,0.,std::f64::consts::TAU,0.]),
        (95,vec![0.,0.,1.,-1.,0.,0.,1.,1.]),
        (96,vec![10.,0.,10.,10.,5.]),
        (96,vec![10.,0.,10.,10.,-5.]),
        (96,vec![10.,0.,10.,10.,-f64::from_bits(1)]),
        (95,vec![0.,0.,-1.25,-2.5,0.,0.,1.,1.]),
        (97,vec![0.,0.,10.,20.,0.,-0.25,-7.,3.]),
        (97,vec![0.,0.,10.,20.,1.,2.,3.,4.,5.,6.,7.,8.,9.,10.]),
        (97,vec![0.,0.,10.,20.,2.,3.]),
        (97,vec![0.,0.,10.,20.]),
        (97,vec![0.,0.,10.,20.,-2.,3.]),
        (98,vec![1.,2.,3.,4.,5.,6.]),
        (98,vec![0.;6]),
        (98,vec![f64::NAN;6]),
    ] {
        for pre in [false,true] {
            let ctx=Context2d::new();
            let p=exact_canvas::Path2d::new();
            if pre {p.move_to(0.,0.)}
            let mut data=vec![op,pre as u8];
            data.extend(doubles(&a));
            let mut err=Ok(());
            match op {
                41=>p.move_to(a[0],a[1]),
                42=>p.line_to(a[0],a[1]),
                43=>p.quadratic_curve_to(a[0],a[1],a[2],a[3]),
                44=>p.bezier_curve_to(a[0],a[1],a[2],a[3],a[4],a[5]),
                45=>p.close_path(),
                90=>p.rect(a[0],a[1],a[2],a[3]),
                95=>err=p.ellipse_with_anticlockwise(a[0],a[1],a[2],a[3],a[4],a[5],a[6],a[7]!=0.),
                96=>err=p.arc_to(a[0],a[1],a[2],a[3],a[4]),
                97=>err=p.round_rect_with_radii(a[0],a[1],a[2],a[3],&a[4..].chunks(2).map(|v|Radius{x:v[0],y:v[1]}).collect::<Vec<_>>()),
                98=>err=p.add_path_with_transformation(&exact_canvas::Path2d::new_with_path_string("M1 2L3 4Q1 2 3 4Z"),&Matrix::new(a[0],a[1],a[2],a[3],a[4],a[5])),
                _=>unreachable!()
            }
            let mut answer=vec![match &err {
                Ok(())=>0,
                Err(e)=>match e.name {
                    "TypeError"=>1,
                    "RangeError" if a.len()==4 || a.len()>12=>2,
                    "RangeError"=>3,
                    "IndexSizeError"=>4,
                    _=>unreachable!()
                }
            }];
            if let Err(e)=err {
                let mut input = vec![answer[0]];
                input.extend(doubles(&a));
                let mut message = e.name.as_bytes().to_vec();
                message.push(0);
                message.extend(e.message.as_bytes());
                emit("path_error",&input,&message);
            }
            ctx.stroke_with_path(&p);
            answer.extend(ctx.take_lists().concat());
            emit("detached",&data,&answer);
        }
    }
}

fn objects() {
    for name in ["", "repeat", "repeat-x", "repeat-y", "no-repeat", "Repeat", "repeat-z", " "] {
        let ctx=Context2d::new();
        exact_canvas::images_in(&ctx.env().images).answer("src",Ok((5,7)),&[]);
        let result=ctx.create_pattern_with_image_handle("src",name);
        let mut answer=vec![];
        match result {
            Ok(Some(pattern)) => {
                pattern.set_transform(&Matrix::new(1.,2.,3.,4.,5.,6.)).unwrap();
                ctx.set_fill_style_canvas_pattern(&pattern);
                ctx.set_stroke_style_canvas_pattern(&pattern);
                for b in ctx.take_lists(){
                    for r in records(&b).unwrap(){
                        if r.op==Op::Pattern { answer.push(r.at(2) as u8); }
                        if r.op==Op::PatternTransform { answer.extend(doubles(&r.operands().collect::<Vec<_>>())); }
                        if matches!(r.op,Op::FillPattern|Op::StrokePattern){answer.push(r.op as u8);}
                    }
                }
            },
            Err(e)=>{assert_eq!(e.name,"SyntaxError"); answer.push(4);},
            _=>unreachable!()
        }
        emit("pattern",name.as_bytes(),&answer);
    }
    for r in [0., -1., f64::INFINITY, f64::NAN, 0.5, 1., 2.] {
        let ctx=Context2d::new();
        let grad=ctx.create_linear_gradient(0.,0.,1.,1.).unwrap();
        let mut status=vec![];
        for v in [grad.add_color_stop_f64(r,"red"),
                ctx.create_radial_gradient(0.,0.,r,0.,0.,1.).map(drop),
                ctx.create_radial_gradient(0.,0.,1.,0.,0.,r).map(drop)] {
            status.push(match v {
                Ok(())=>0,
                Err(e) if e.name=="TypeError"=>1,
                Err(e) if e.name=="IndexSizeError"=>if e.message.contains("r1"){3}else{2},
                _=>unreachable!()
            });
        }
        emit("gradient",&r.to_le_bytes(),&status);
    }
}

fn pen_queries() {
    let mut ctx=Context2d::new();
    let mut tape=Vec::new();
    for raw in include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/cases.txt")).lines() {
        let line=raw.trim();
        if line.starts_with("## ") {
            ctx=Context2d::new();
            tape.clear();
            continue;
        }
        let read=line.strip_prefix("? ").and_then(|q|q.split_once(" =>")).map(|(q,_)|q);
        let field=read.unwrap_or_else(||line.split([' ','(']).next().unwrap());
        let op=match field {
            "save"=>1, "restore"=>2, "reset"=>3, "lineWidth"=>14, "lineCap"=>15,
            "lineJoin"=>16, "miterLimit"=>17, "setLineDash"|"getLineDash()"=>18,
            "lineDashOffset"=>19, "globalAlpha"=>20, "globalCompositeOperation"=>21,
            "shadowBlur"=>23, "shadowOffsetX"=>24, "shadowOffsetY"=>124,
            "imageSmoothingEnabled"=>25, "imageSmoothingQuality"=>125,
            _=>continue,
        };
        if let Some(q)=read {
            tape.push(op);
            emit("getter",&tape,query(&ctx,q).as_bytes());
            tape.pop();
            continue;
        }
        call(&ctx,&mut None,line).unwrap();
        tape.push(op);
        if op<=3 {continue}
        let value=if op==18 {parse_value(line.strip_prefix("setLineDash(").unwrap()).0}
                  else {parse_value(line.split_once(" = ").unwrap().1).0};
        let mut data=vec![];
        match value {
            V::L(a)=>for item in a { data.extend(n(&item).to_le_bytes()) },
            V::B(b)=>data.extend((b as u8 as f64).to_le_bytes()),
            V::S(s)=>data.extend(s.bytes()),
            V::N(num)=>data.extend(num.to_le_bytes()),
            _=>unreachable!(),
        }
        tape.push(data.len().try_into().unwrap());
        tape.extend(data);
    }
}
