include!("rows_reference.inc");
fn emit(op: u32, w: &[u64], s: &[u8], t: &[u8]) {
    let mut raw = Vec::new();
    for n in [op, s.len() as u32, t.len() as u32] {
        raw.extend(n.to_le_bytes())
    }
    assert!(w.len() <= 6);
    for &v in w {
        raw.extend(v.to_le_bytes());
    }
    raw.resize(60, 0);
    raw.extend(s);
    raw.extend(t);
    let text: String = raw.iter().map(|b| format!("{b:02x}")).collect();
    println!("{} {text}", if op>=15 {"extended"} else {"rows"});
}
fn strings() {
    for s in [
        "",
        " ",
        " 1px  2px\t3px ",
        "8px calc(50% - 4px)",
        "1px\u{85}2px\u{a0}3px",
        "1px\r\n\u{c}2px",
        "10px / 20px",
        "10px/20px",
        "calc(20px / 2) 0",
        "))(/)",
        " ( ( / a ) b ) /",
        "/",
        " ( ",
        " )\t1(",
        "(a(b) / c)",
        "🙂/",
        "\x0b",
        "a\u{c}b",
        "( )z )",
        "a() b",
        "a((b) c",
        "a)b",
        "()",
        "(())",
        " 0 ",
        "0",
        "-0",
        "+0",
        "-1",
        "+",
        "-",
        "2147483646",
        "2147483647",
        "2147483648",
        "-2147483647",
        "-2147483648",
        "-2147483649",
        "/0",
        ":",
        "99",
        "000000000000000000000000001",
        "auto",
        " AuTo ",
        "text",
        "cap",
        "ex",
        "text-alphabetic",
        "cap-alphabetic",
        "ex-alphabetic",
        "Cap",
        "ex-",
        "cap-alphabeticx",
        "text-alphabeticx",
        "ex-alphabeticx",
        "normal",
        "\u{2003}NOrmal\t",
        "px",
        "0px",
        "-0px",
        "-1px",
        "0pX",
        "+1PX",
        "-1e-99px",
        "3.4028234e38px",
        "3.4028235e38px",
        ".5in",
        "1cm",
        "1mm",
        "3pt",
        "4PC",
        "0%",
        "%",
        "1em",
        "-1.5%",
        "1e99%",
        "1e99in",
        "in",
        "2in",
        "3e38in",
        "🙂%",
        "aπ",
        "pxPX",
    ] {
        let v: Vec<u8> = spans(s).iter().flat_map(|n| n.to_le_bytes()).collect();
        emit(
            1,
            &[
                flag(sides::elliptical(s)),
                edge(s),
                auto(s),
                line(StyleValue::Text(s.into())),
                abs(s),
            ],
            s.as_bytes(),
            &v,
        );
    }
    for id in StyleId::ALL {
        let inh = StyleMask::INHERITED.has(id);
        emit(
            2,
            &[
                id.bit() as u64,
                kind(id),
                flag(style::takes_text(id)),
                flag(style::ks_rows_admits(id)),
                flag(inh),
                flag(StyleValue::text_unsets("inherit", id)),
            ],
            b"inherit",
            &[],
        );
    }
    for id in [0, 1, 61, 62, 63, 74, 75, 76, 156, 157, 158, 191, 192, 193].map(|i| StyleId::ALL[i])
    {
        for s in [
            "",
            " \t",
            " \u{a0}Unset",
            "INHERIT",
            "currENTColor",
            " NoNE ",
            "normal",
            "auto",
        ] {
            emit(
                2,
                &[
                    id.bit() as u64,
                    kind(id),
                    flag(style::takes_text(id)),
                    flag(style::ks_rows_admits(id)),
                    flag(StyleMask::INHERITED.has(id)),
                    flag(StyleValue::text_unsets(s, id)),
                ],
                s.as_bytes(),
                &[],
            );
        }
    }
}
fn boxes() {
    for (i, id) in sides::FAMILIES.into_iter().flatten().enumerate() {
        emit(14, &[i as u64, id.bit() as u64], &[], &[]);
    }
    for count in [0, 1, 2, 3, 4, 5, 1 << 32, usize::MAX] {
        for index in [0, 1, 2, 3, 4, 1 << 32, usize::MAX] {
            emit(
                3,
                &[count as u64, index as u64, sides::pick(count, index) as u64],
                &[],
                &[],
            )
        }
    }
    let ids = [
        StyleId::Top,
        StyleId::Right,
        StyleId::Bottom,
        StyleId::Left,
        StyleId::InsetBlockStart,
        StyleId::InsetBlockEnd,
        StyleId::InsetInlineStart,
        StyleId::InsetInlineEnd,
    ];
    for mask in [0, 1, 15, 16, 32, 48, 64, 128, 192, 240, 255u64] {
        for written in [0, 1, 2, 4, 8, 15, 16, 32, 63, 64, 128, 240, 255] {
            let mut s = StyleProps::default();
            for (i, &id) in ids.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    s.mask.set(id)
                }
                if written & (1 << i) != 0 {
                    s.written.set(id)
                }
            }
            for rtl in [false, true] {
                let mut called = false;
                let rows = s.inset_rows(|| {
                    called = true;
                    if rtl {
                        Direction::Rtl
                    } else {
                        Direction::Ltr
                    }
                });
                let sides = rows.map(|(id, _)| ids.iter().position(|n| *n == id).unwrap() as u8);
                emit(4, &[mask, written, flag(rtl), flag(called)], &[], &sides);
            }
        }
    }
    for x in [Overflow::Visible, Overflow::Auto] {
        for y in [Overflow::Visible, Overflow::Clip] {
            for n in [0., -0., 1., -1., f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
                let mut s = StyleProps::default();
                s.overflow_x = x;
                s.overflow_y = y;
                s.rare.hit_slop_top = Dimension::Points(n);
                s.rare.hit_slop_right = Dimension::Points(n);
                s.rare.hit_slop_bottom = Dimension::Points(n);
                s.rare.hit_slop_left = Dimension::Points(n);
                let a = s.hit_slop(&Env::default());
                assert!(a.iter().all(|&v| f(v) == f(a[0])));
                emit(
                    5,
                    &[
                        flag(x == Overflow::Visible),
                        flag(y == Overflow::Visible),
                        f(n),
                        f(a[0]),
                    ],
                    &[],
                    &[],
                );
            }
        }
    }
}
fn dims() {
    let e = Env::default();
    let mut v = vec![Dimension::Auto];
    for size in [
        IntrinsicSize::MinContent,
        IntrinsicSize::MaxContent,
        IntrinsicSize::FitContent,
    ] {
        v.push(Dimension::Intrinsic(size))
    }
    for unit in ViewportUnit::ALL {
        v.push(Dimension::Viewport(unit, 100.))
    }
    for edge in Edge::ALL {
        for n in [0., -0., 12., -4., f32::INFINITY] {
            v.push(Dimension::Env(edge, n));
            v.push(Dimension::Region(Region::ALL[0], edge, n));
        }
    }
    for n in [
        0.,
        -0.,
        f32::from_bits(1),
        f32::from_bits(51),
        12.,
        50.,
        -2.,
        f32::MAX,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ] {
        v.push(Dimension::Points(n));
        v.push(Dimension::Percent(n));
        v.push(Dimension::Calc(n, -16.));
        v.push(Dimension::Calc(50., n));
    }
    v.push(Dimension::Calc(50., 8.5));
    v.push(Dimension::Calc(100., -16.));
    for var in SegmentVar::ALL {
        v.push(Dimension::Segment(var, 0, 0, 0.))
    }
    for s in ["min(1px, 20%)", "clamp(4px, 12%, 19px)"] {
        v.push(Dimension::Compare(style::Comparison::from_css(s).unwrap()));
    }
    for d in v {
        let (t, [a, b, c, _], _) = dim(&d);
        let flags = flag(d.is_finite()) | flag(d.has_percent()) << 1 | flag(d.directionless()) << 3;
        let mut out = String::new();
        css::dimension_into(&mut out, &d);
        emit(6, &[t as u64, a, b, c, flags], &[], out.as_bytes());
        let resolved = d.resolve(&e);
        let (t, [a, b, _, _], _) = dim(&resolved);
        for basis in [0., -3.5, 200.] {
            let wide = if let Dimension::Compare(tree) = &resolved {
                tree.wide(&e, Some(basis as f64)).unwrap_or(0.)
            } else {
                0.
            };
            emit(
                7,
                &[
                    t as u64,
                    a,
                    b,
                    f(basis),
                    wide.to_bits(),
                    f(d.at_basis(&e, basis)) | flag(d.lp_is_zero(&e)) << 32,
                ],
                &[],
                &[],
            );
        }
    }
}
fn heights() {
    for n in [
        0.,
        -0.,
        1.,
        1.5,
        24.,
        0.1,
        1e-7,
        1e21,
        16_777_218.,
        123_456_784.,
        -123_456_784.,
        999_999_936.,
        -1e9,
        1e9,
        1_000_000_064.,
        f32::from_bits(1),
        -1.,
        f32::MAX,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
    ] {
        let mut out = String::new();
        css::number_into(&mut out, n);
        emit(8, &[f(n)], &[], out.as_bytes());
        for (tag, h) in [
            LineHeight::Normal,
            LineHeight::Number(n),
            LineHeight::Length(n),
        ]
        .into_iter()
        .enumerate()
        {
            for font in [0., -2., 1.25] {
                let value = h.resolve(font);
                emit(
                    9,
                    &[
                        tag as u64,
                        f(n),
                        f(font),
                        flag(h.is_finite()) | flag(h.is_valid()) << 1 | flag(value.is_some()) << 2,
                        f(value
                            .map(|x| if x.is_nan() { f32::NAN } else { x })
                            .unwrap_or_default()),
                    ],
                    &[],
                    h.css().as_bytes(),
                );
            }
        }
    }
    for n in [
        0.,
        -0.,
        f64::from_bits(1),
        -f64::from_bits(1),
        -1.,
        -2.,
        1.,
        2.,
        1.5,
        2.5,
        -2.5,
        2147483648.,
        -2147483648.,
        f32::MAX as f64,
        f64::MAX,
        f64::MIN,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        for (lo, hi) in [
            (-1., 1.),
            (-2., 2.),
            (i32::MIN as f64, i32::MAX as f64),
            (f64::MIN, f64::MAX),
        ] {
            let (code, x) = match style::ks_rows_int(StyleValue::Number(n), lo, hi) {
                Ok(x) => (0, x as u64),
                Err(StyleValueError::WrongKind {
                    style: StyleId::ZIndex,
                    expected: "integer",
                }) => (1, 0),
                Err(StyleValueError::OutOfRange {
                    style: StyleId::ZIndex,
                }) => (2, 0),
                r => panic!("{r:?}"),
            };
            emit(
                10,
                &[
                    n.to_bits(),
                    lo.to_bits(),
                    hi.to_bits(),
                    code,
                    x,
                    line(StyleValue::Number(n)),
                ],
                &[],
                &[],
            );
        }
    }
    let mut list = vec![
        Unit::Rem,
        Unit::Em,
        Unit::Ramp(0),
        Unit::TextStyle(0),
        Unit::TextStyleAtMost(0),
        Unit::Hairline,
    ];
    for v in ViewportUnit::ALL {
        list.push(Unit::Viewport(v))
    }
    for u in list {
        let (tag, unit) = match u {
            Unit::Rem => (0, 0),
            Unit::Em => (1, 0),
            Unit::Viewport(v) => (2, v as u64),
            Unit::Ramp(_) => (3, 0),
            Unit::TextStyle(_) => (4, 0),
            Unit::TextStyleAtMost(_) => (5, 0),
            Unit::Hairline => (6, 0),
            _ => (7, 0),
        };
        let basis = u.basis(16., 16., 1., &Env::default());
        for hair in [None, Some("var(--exact-hairline, 1px)")] {
            for n in [1.5, 19.] {
                let mut out = String::new();
                let ok = css::relative_into(&mut out, u.clone(), n, hair);
                emit(
                    11,
                    &[tag, unit, f(n), f(basis), flag(hair.is_some()), flag(ok)],
                    &[],
                    out.as_bytes(),
                );
            }
        }
    }
}
fn finite() {
    nested_payloads();
    for v in [
        0.,
        1.,
        -3.,
        f64::MAX,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ] {
        emit(
            12,
            &[
                1,
                v.to_bits(),
                0,
                flag(style::ks_rows_check(RowValue::Number(v))),
            ],
            &[],
            &[],
        );
        for w in [0., f32::INFINITY] {
            let x = v as f32;
            let vec = RowValue::Vec2(Vec2 { x, y: w });
            emit(
                12,
                &[2, f(x), f(w), flag(style::ks_rows_check(vec))],
                &[],
                &[],
            );
            let d = svg::DashArray(vec![x, w]);
            emit(
                12,
                &[
                    3,
                    f(x),
                    f(w),
                    flag(style::ks_rows_check(RowValue::DashArray(&d))),
                ],
                &[],
                &[],
            );
        }
        let n = v as f32;
        let h = LineHeight::Number(n);
        emit(
            12,
            &[
                4,
                f(n),
                0,
                flag(style::ks_rows_check(RowValue::LineHeight(h))),
                flag(h.is_finite()),
            ],
            &[],
            &[],
        );
    }
    emit(
        12,
        &[0, 0, 0, flag(style::ks_rows_check(RowValue::Enum("")))],
        &[],
        &[],
    );
    for mut m in [
        StyleMask::EMPTY,
        StyleMask::ALL,
        StyleMask::RESERVED,
        StyleMask::of(StyleId::ZIndex),
    ] {
        for _ in 0..3 {
            let mut s = StyleProps::default();
            s.mask = m;
            let ids: Vec<_> = m.iter().map(|id| id.bit() as u8).collect();
            assert_eq!(s.check_finite(), Ok(()));
            let mut seed = 0x9e37_79b9_7f4a_7c15 ^ m.words[0];
            emit(13, &m.words, &[], &ids);
            for w in &mut m.words {
                *w = next(&mut seed)
            }
        }
    }
    let mut s = StyleProps::default();
    s.line_height = LineHeight::Length(f32::NAN);
    s.mask.set(StyleId::LineHeight);
    assert_eq!(s.check_finite(), Err(StyleId::LineHeight));
}
fn main() {
    grid_fields();
    strings();
    boxes();
    dims();
    heights();
    finite();
    output();
    colors();
    inputs();
}
fn output(){
    for s in ["auto","text","cap","ex","text-alphabetic","cap-alphabetic","ex-alphabetic","","wrong"]{
        emit(16,&[],s.as_bytes(),css::text_box_edge(s).as_bytes())
    }
    for n in [0.,1.,-0.,f32::NAN,f32::INFINITY]{
        for (tag,h) in [LineHeight::Normal,LineHeight::Number(n),LineHeight::Length(n)].into_iter().enumerate(){
            emit(17,&[4,tag as u64,f(n),0,flag(style::ks_rows_check(RowValue::LineHeight(h)))],&[],&[])
        }
        for d in [Dimension::Auto,Dimension::Points(n),Dimension::Calc(n,0.),Dimension::Calc(0.,n)]{
            let (tag,[a,b,_,_],_)=dim(&d);
            emit(17,&[6,tag as u64,a,b,flag(style::ks_rows_check(RowValue::Dimension(d)))],&[],&[])
        }
    }
    for linked in [false,true] {
        if linked {style::link_segments()}
        for v in SegmentVar::ALL{
            for n in [-0.,1.5,-4.]{
                let mut out=String::new();
                css::dimension_into(&mut out,&Dimension::Segment(v,3,7,n));
                emit(15,&[256,8+v as u64,f(n),3,7,flag(style::env::linked())],&[],out.as_bytes())
            }
        }
    }
    for text in ["min(1px,20%)","clamp(4px,12%,19px)"]{
        let expr=style::Comparison::from_css(text).unwrap();
        let mut src=String::new();
        expr.css(&mut src);
        let mut out=String::new();
        css::dimension_into(&mut out,&Dimension::Compare(expr.clone()));
        emit(15,&[257,24],src.as_bytes(),out.as_bytes());
        out.clear();
        assert!(css::relative_into(&mut out,Unit::FontMath(expr),0.,None));
        emit(15,&[259,7],src.as_bytes(),out.as_bytes())
    }
    for text in ["","var(--exact-hairline, 1px)","𝄞"]{
        let mut out=String::new();
        assert!(css::relative_into(&mut out,Unit::Hairline,1.,Some(text)));
        emit(15,&[259,6],text.as_bytes(),out.as_bytes())
    }
    for n in [1.5,19.,-0.]{
        let cap=Unit::TextStyleAtMost(0);
        let base=cap.basis(16.,16.,1.,&Env::default());
        let mut out=String::new();
        assert!(css::relative_into(&mut out,cap,n,None));
        emit(15,&[258,5,f(n),f(base)],&[],out.as_bytes())
    }
}
fn colors(){
    for raw in [0u32,1,255,0x0102_0304,0x89ab_cdef,u32::MAX]{
        let [r,g,b,a]=raw.to_be_bytes();
        let col=Color::rgba(r,g,b,a);
        let bits=u32::from_be_bytes([col.r(),col.g(),col.b(),col.a()]);
        let value=ColorValue::from(col);
        emit(18,&[raw.into(),col.0.into(),bits.into(),flag(value.is_scheme_aware()),value.resolve(false).0.into()],&[],&[]);
    }
    for x in [-17.,-16.,-15.999,-1.,-0.5/2048.,-0.,0.,0.5/2048.,0.5,1.,15.999,16.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN]{
        let v=ColorValue::moving([x,-x,1.],x);
        let ColorValue::Moving([r,g,b],a)=v else{panic!()};
        let raw=r as u16 as u64 | (g as u16 as u64)<<16 | (b as u16 as u64)<<32 | (a as u64)<<48;
        let ([r,g,b],a)=v.moving_linear().unwrap();
        emit(19,&[x.to_bits(),(-x).to_bits(),raw,flag(v.is_scheme_aware())],&[],&[r,g,b,a].into_iter().flat_map(f64::to_le_bytes).collect::<Vec<_>>());
    }
    for s in ["", "  #abc", "transparent", "red", "bad", "x,y", "rgb(0,0,0),x",
              "light-dark()", "light-dark(a)", "light-dark(#fff,#1234)", "light-dark(red,blue)",
              "light-dark(rgb(0,0,0),red)", "light-dark(red,x)", "light-dark(x,red)", "light-dark(#fff,#000",
              "light-dark(#fff,#000) ", "Light-Dark(red,blue)", "light-dark(transparent, transparent)",
              "-exact-platform-color(", "CoLoR(--", "color(--xyz 1 0 0)", "x),("]{
        let (comma,pair)=style::ks_rows_pair_info(s);
        let mut words=[comma.map_or(u32::MAX,|i|i as u32) as u64,0,0,0,0,0];
        if let Some(ColorValue::LightDark(l,r))=pair{
            let v=pair.unwrap();
            words[1]=1;
            words[2]=l.0 as u64 | (r.0 as u64)<<32;
            words[3]=v.resolve(false).0.into();
            words[4]=v.resolve(true).0.into();
            assert!(v.is_scheme_aware());
            assert_eq!(ColorValue::parse_light_dark(s),pair)
        }else{assert_eq!(pair,None);let _=ColorValue::parse_light_dark(s);}
        words[5]=Color::parse(s).map_or(0,|c|1<<32 | c.0 as u64);
        emit(20,&words,s.as_bytes(),&[]);
    }
    for n in [-1.,-0.,0.,1.5,255.,4294967295.,4294967296.,f64::NAN,f64::INFINITY]{
        let c=match StyleValue::Number(n).color_value(StyleId::TextColor){
            Ok(ColorValue::Fixed(c))=>1<<32|c.0 as u64,
            Err(StyleValueError::WrongKind{style:StyleId::TextColor,expected:"color"})=>2<<32,
            _=>panic!()
        };
        emit(21,&[n.to_bits(),c],&[],&[])
    }
    for (id,s,key) in [(StyleId::TextColor,"AuTo","auto"),(StyleId::TextColor,"red","auto"),(StyleId::TextStrokeColor,"1px blue","currentColor"),(StyleId::TextStrokeColor,"currentcolor","currentColor")]{
        let v=style::ks_rows_keyword_info(StyleValue::Text(s.into()),id,key).unwrap();
        let action=if v.is_none(){0}else if id==StyleId::TextStrokeColor{2}else{1};
        emit(22,&[id.bit() as u64,action],s.as_bytes(),key.as_bytes())
    }
}
fn inputs(){
    for n in [-0.,0.,1.,-1.,-1e-100,1e-100,f64::MAX,f64::MIN,f64::from_bits(1),f64::INFINITY,f64::NEG_INFINITY,f64::NAN]{
        for (kind,v) in [(0,StyleValue::Number(n)),(2,StyleValue::Percent(n)),(3,StyleValue::Auto),(4,StyleValue::Vec2(n as f32,1.))]{
            let result=style::ks_rows_string(v.clone());
            let code=match &result{Ok(_)=>1,Err(StyleValueError::WrongKind{expected:"text",..})=>0,_=>panic!()};
            emit(23,&[kind,n.to_bits(),code],&[],result.unwrap_or_default().as_bytes());
            for id in [StyleId::Width,StyleId::ShapeMargin,StyleId::Opacity]{
                let got=float(id,v.clone());
                emit(24,&[id.bit() as u64,kind,n.to_bits(),got],&[],&[])
            }
            for id in [StyleId::Translate,StyleId::TranslatePercent,StyleId::TranslateVelocity]{
                let (ok,bits)=match style::ks_rows_vector(id,v.clone()){
                    Ok(x)=>(1,f(x.x)|(f(x.y)<<32)),
                    Err(StyleValueError::WrongKind{expected:"vec2",..})=>(0,0),
                    other=>panic!("{other:?}")
                };
                emit(25,&[id.bit() as u64,kind,n.to_bits(),ok,bits,f(n as f32)],&[],&[])
            }
        }
    }
    for text in [""," 1.5px","-.5px","2PX","px","0px","-0px","1e999px","-1e-100px","1.px","0 px","1%","1.5px\u{a0}"]{
        emit(24,&[94,1,0,float(StyleId::ShapeMargin,StyleValue::Text(text.into()))],text.as_bytes(),&[]);
    }
    for id in [StyleId::Width,StyleId::MaxWidth,StyleId::MaxHeight,StyleId::Left]{
        for text in ["","none"," NONE ","\u{a0}none","min-content","MAX-content","fit-content","0","2px","1in","20%"," 2VW ","1cq","bad"]{
            let (tag,a,kind)=length(id,StyleValue::Text(text.into()),false);
            emit(26,&[id.bit() as u64,1,0,tag,a,kind],text.as_bytes(),&[])
        }
    }
    for (tag,n,v) in [(0,2.,StyleValue::Number(2.)),(0,f64::MAX,StyleValue::Number(f64::MAX)),(2,25.,StyleValue::Percent(25.)),(2,f64::NAN,StyleValue::Percent(f64::NAN)),(3,0.,StyleValue::Auto),(4,0.,StyleValue::Vec2(1.,2.))]{
        let (t,a,k)=length(StyleId::Width,v,false);
        emit(26,&[0,tag,n.to_bits(),t,a,k],&[],&[]);
    }
    let mut env=Env::default();
    env.viewport_width=120.;
    env.viewport_height=75.;
    for unit in ViewportUnit::ALL{
        for n in [0.,1.,-50.,f32::MAX,f32::NAN]{
            let d=Dimension::Viewport(unit,n);
            let Dimension::Points(p)=d.resolve(&env) else{panic!()};
            emit(27,&[14+unit as u64,f(n),f(unit.basis(&env)),f(p)],&[],&[])
        }
    }
    for x in [-1.,0.,-0.,f32::from_bits(1),1.,f32::NAN]{
        for d in [Dimension::Auto,Dimension::Points(x),Dimension::Percent(x),Dimension::Calc(0.,x)]{
            let mut props=StyleProps::default();
            props.padding_top=d.clone();
            let (tag,[a,_,_,_],_)=dim(&d);
            emit(28,&[tag as u64,a,flag(props.unpadded(&env))],&[],&[])
        }
    }
    let mut s=StyleProps::default();
    s.width=Dimension::Segment(SegmentVar::ALL[0],14,14,1.);
    s.mask.set(StyleId::Width);
    assert!(s.width.undefined_segment(&env));
    let initial=s.env_resolved(&env);
    assert_eq!(initial.width,Dimension::Auto);
    emit(29,&[0,3,0],&[],&[]);
    for text in ["min(20%, 4px)","env(safe-area-inset-top)","calc(2px + 3px)"]{
        let d=style::ks_rows_length_info(StyleId::Width,StyleValue::Text(text.into()),true).unwrap();
        assert_eq!(d.at_basis(&env,100.),Dimension::parse_env(text).unwrap().at_basis(&env,100.))
    }
}

fn nested_payloads() {
    use exact_motion::{Animations,Animation,Transition,TimingFunction,Easing};
    for n in [0.,1.,-1.,f64::NAN,f64::INFINITY,f64::NEG_INFINITY] {
        let t=Transitions(vec![Transition{duration:n,..Transition::INITIAL}]);
        let a=Animations(vec![Animation{duration:n,..Default::default()}]);
        assert_eq!(style::ks_rows_check(RowValue::Transitions(&t)),n.is_finite());
        assert_eq!(style::ks_rows_check(RowValue::Animations(&a)),n.is_finite());
        let t=Transitions(vec![Transition{timing:TimingFunction::Easing(
            Easing::CubicBezier{x1:0.,y1:n,x2:0.5,y2:1.}),..Transition::INITIAL}]);
        assert_eq!(style::ks_rows_check(RowValue::Transitions(&t)),n.is_finite());
        let tracks=GridTracks::from_tracks(vec![GridTrack::Fr(n as f32)]);
        assert_eq!(style::ks_rows_check(RowValue::Tracks(&tracks)),n.is_finite());
        let blur=style::BackdropFilter(vec![style::BackdropOp::Blur(n as f32)]);
        assert_eq!(style::ks_rows_check(RowValue::BackdropFilter(&blur)),n.is_finite() && n>=0.);
    }
}

fn grid_fields(){
    use exact_kernel_style::wire::codec::{Reader,Writer};
    let mut s=StyleProps::default();
    let mut mask=StyleMask::EMPTY;
    for (id,text) in [(StyleId::GridAutoFlow,"column"),(StyleId::GridTemplateColumns,"1fr 2fr"),
        (StyleId::GridTemplateRows,"none"),(StyleId::GridColumn,"1 / 2"),(StyleId::GridRow,"auto"),
        (StyleId::JustifyItems,"start")]{
        mask.set(id);
        style::set_grid_dynamic(&mut s,id,&StyleValue::Text(text.into())).unwrap();
    }
    let mut w=Writer::new();
    style::encode_grid_rows(&s,mask,&mut w);
    let mut copy=StyleProps::default();
    for cut in 0..w.len(){
        let mut r=Reader::new(&w.as_slice()[..cut]);
        assert!(style::decode_grid_rows(&mut copy,mask,&mut r).is_err());
    }
    let mut r=Reader::new(w.as_slice());
    style::decode_grid_rows(&mut copy,mask,&mut r).unwrap();
    assert!(r.is_empty());
    let mut out=Writer::new();
    style::encode_grid_rows(&copy,mask,&mut out);
    assert_eq!(out.as_slice(),w.as_slice());
    assert_eq!(copy.grid_auto_flow,s.grid_auto_flow);
    assert_eq!(copy.justify_items,s.justify_items);
}
