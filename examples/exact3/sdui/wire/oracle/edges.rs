use super::*;

pub fn deep() {
    use FormulaExpr::*;
    for (long, count) in [(true,0),(false,5),(false,0)] {
        let mut expr=Lit(ScalarValue::Number(1.));
        for _ in 0..5000 { expr=Unary(UnaryOp::Neg, Box::new(expr)); }
        let name=if long { "x".repeat(65) } else { "x".into() };
        let f=Frame::Skeleton{
            skeleton_id:1,version:1,
            cells:vec![CellDef{name,init:ScalarValue::Bool(false)}],
            tables:vec![],calcs:vec![CalcDef{name:"c".into(),expr}],
            series:vec![SeriesDef{name:"s".into(),from:Cell(0),to:Cell(0),max_points:1,x_expr:LoopVar,y_expr:LoopVar};count],
            nodes:vec![],style_ir:vec![]
        };
        let mut t=Tape::default();
        t.frame(&f);
        for p in [Profile::Sandboxed,Profile::FirstParty] {
            let ans=r::try_encode_frame(p,&f);
            record(28,p as u64,&t.data,&t.words,status(&ans),&[],&[]);
        }
    }
}

pub fn names() {
    for s in CANONICAL_WIDGET_NODE_KIND_NAMES.iter().chain(RESERVED_UNRENDERED_KIND_NAMES)
        .chain(CANONICAL_NUM_FMT_NAMES).chain(CANONICAL_CHART_MARKS)
        .chain(&["", "unknown", "usd", "pct", "sqrt", "abs", "mod", "button!","preview-car"]) {
        record(29,0,s.as_bytes(),&[],0,&[],&[
            node_kind_from_rendered_name(s).map_or(255,|x|x as u64),
            is_reserved_unrendered_kind_name(s) as u64,
            is_wire_container_name(s) as u64,chart_mark_from_name(s).unwrap_or(255)as u64,
            MathFn::from_name(s).map_or(255,|x|x as u64),
            NumFmt::from_name(s).map_or(255,|x|x as u64),
        ]);
    }
    for i in 0..=u8::MAX {
        let k=NodeKind::from_tag(i);
        record(30,i.into(),&[],&[],0,&[],&[
            k.map_or(255,|x|x as u64),
            k.is_some_and(NodeKind::is_reserved_unrendered) as u64,
            k.is_some_and(NodeKind::is_first_party_only) as u64,
            k.is_some_and(is_wire_container) as u64,
            NumFmt::from_tag(i).map_or(255,|x|x as u64)
        ]);
    }
    for v in [-0.499999999999, -0.5, 0.125, 1.2, 1.23,1.001,1000., 1000000., -1234567.89, 1e15, 12345.6] {
        for tag in [0,1,2,4,6,9] {tap::format_number(v,NumFmt::from_tag(tag).unwrap());}
    }
    for x in [0.,1.,-0.,0.1,0.12,0.01,1e-6,1e-7,1e21,1e18,1e17,1.125,1.2345678901234567,1.5,2.,f64::MIN_POSITIVE,f64::INFINITY,f64::NAN,f64::MAX,f64::from_bits(1),-12.5] {
        record(31,x.to_bits(),&[],&[],0,format_canonical_json_number(x).as_bytes(),&[]);
    }
    for b in [&b"zzzzz"[..],b"SPT1",b"SPT1\x01",b"SPT1\x00.",b"SPT1\x00",b"SPT1\x01\x03\x00\x00\x00"] {
        let _=tap::StylePresetTable::decode(b);
    }
}
