#[cfg(test)]
pub(super) fn harvest(dst:&mut std::fs::File,plan:&Plan) {
    use super::web_harvest::emit;
    emit(dst,"definitions",0,&[],Ok(definitions()));
    let mut inputs=vec![
        vec![],
        vec!["abc","0",""],
        vec!["x","0","a"],
        vec!["exact-gesture","0","long <script>-->\u{2028}\u{2029}\n\""],
        vec!["word1","1","","other","2","s0","more","0","é"],
        vec!["a","2","foo()","b","2","y"],
        vec!["exact-selection-color","2","s0"],
        vec!["exact-selection-background","0","blue"],
        vec!["exact-scrollbar-color","0","red"],
        vec!["a","0","a","b","0","b"],
        vec!["a","3",""],
        vec!["a","4",""],
    ];
    for word in ["","0","-","-a","a-","a--a","Ab","zz-2","word-a9","z9-z","aa_b","k","s","symbol","symbol-foo","bitmap","exact","exact-preview","head-title","selection","length","scope","é","foo-bar","quote\""] {
        inputs.push(vec![word,"0","ok"]);
    }
    for native in [false,true] {
        for fields in &inputs {
            let mut pairs=Vec::new();
            for f in fields.chunks_exact(3) {
                pairs.push(if f[1]=="4"{entry("k".into(),false)}else{known(Value::str(f[0])).unwrap()});
                pairs.push(match f[1] {
                    "0"=>known(Value::str(f[2])).unwrap(),
                    "1"=>known(Value::NONE).unwrap(),
                    "2"=>entry(f[2].into(),false),
                    _=>known(Value::str("\0")).unwrap()
                });
            }
            let result=if native { lower_native(plan,pairs) } else { lower(plan,pairs) };
            emit(dst,"dataset",native as u64,fields,result.map(|e|e.js));
        }
    }
}

#[cfg(test)]
pub(super) fn harvest_constants(dst:&mut std::fs::File) {
    use super::web_harvest::emit;
    use exact_plan::{asm::Asm,builder::PlanBuilder};
    let mut builder=PlanBuilder::new(0,1);
    let mut inputs=vec![];
    for s in [r#"{}"#,r#"{"b":"old","a":"1","b":"2"}"#,
        r#"{"z":"🙂","a":"<tag>-->" }"#,r#"{"name":"\uD83D\uDE00"}"#,
        r#"{"\u007a":"1","a":"\t\n\r","z":"2"}"#,r#"{"exact-selection-color":"blue"}"#,
        "  { \n \"label\" \t:\r \"x\" } ",r#"{"name":"a\u0000b"}"#,
        r#"{"x":"bad"}"#,r#"{"a":42}"#,r#"{"key":"x",}"#,r#"{"a":"\uD800"}"#,
        r#"{"a":"b"}[]"#,"{","[]","null",""] {
        let mut asm=Asm::new();
        asm.str(builder.str(s));
        inputs.push((s,builder.code(asm)));
    }
    let compiled=builder.finish().unwrap();
    let plan=Plan::new(&compiled);
    for (s,code) in inputs {
        let folded=constant_dataset(&plan,code);
        emit(dst,"constant",0,&[s],folded.clone().unwrap_or_else(||Err("live".into())));
        let native=if folded.is_some() {
            collect_native_props(&plan,code,&super::Scope::default())
        }else{Err("live".into())};
        emit(dst,"constant",1,&[s],native);
    }
}

#[cfg(test)]
pub(super) fn harvest_status(dst:&mut std::fs::File) {
    use super::web_harvest::emit;
    use exact_plan::{asm::Asm,builder::PlanBuilder,ResourcesId};
    let mut builder=PlanBuilder::new(0,1);
    let mut codes=vec![];
    let id=ResourcesId(0);
    for which in 0..3 {
        for n in 0..3 {
            let mut code=Asm::new();
            match which {
                0=>code.pending_resource(id),
                1=>code.failed_resource(id),
                _=>code.failure_resource(id)
            };
            if n!=0 { code.call(Stdlib::ToString); }
            if n==2 { code.simple(Opcode::Not); }
            codes.push(builder.code(code));
        }
    }
    for (local,field) in [(0,0),(0,1),(1,0)] {
        let mut code=Asm::new();
        let no=code.label();
        let done=code.label();
        code.failure_resource(id).jump_if_none(no).simple(Opcode::Unwrap)
            .bind_local().load_local(local).field(field).drop_local().jump(done)
            .place(no).simple(Opcode::Pop).str(builder.str("")).place(done);
        codes.push(builder.code(code));
    }
    let compiled=builder.finish().unwrap();
    let plan=Plan::new(&compiled);
    for code in codes {
        let data:String=plan.code(code).iter().map(|b|format!("{b:02x}")).collect();
        emit(dst,"status",0,&[&data],Ok(if status_text(&plan,code){"1"}else{"0"}.to_owned()));
    }
}

#[cfg(test)]
pub(super) fn harvest_groups(dst:&mut std::fs::File) {
    use super::web_harvest::emit;
    use exact_plan::{asm::Asm,builder::PlanBuilder};
    let mut builder=PlanBuilder::new(0,1);
    let mut codes=vec![];
    for n in 0..=6 {
        let mut a=Asm::new();
        for i in 0..n {
            a.str(builder.str(["title","active","total","record","exact-selection-color","more"][i]));
            match i {
                0=>a.str(builder.str("active")),
                1=>a.bool(true),
                2=>a.number(-2.0),
                3=>a.load_param(0),
                4=>a.str(builder.str("blue")),
                _=>a.simple(Opcode::None),
            };
        }
        a.native_props(n as u32);
        codes.push(builder.code(a));
    }
    let compiled=builder.finish().unwrap();
    let plan=Plan::new(&compiled);
    for code in codes {
        let mut args=vec![plan.code(code).iter().map(|b|format!("{b:02x}")).collect::<String>()];
        for i in exact_plan::bytecode::instructions(plan.code(code)).flatten() {
            args.push(if i.op==Opcode::Str {plan.str(exact_plan::StrId(i.args[0] as u32)).into()}else{String::new()});
        }
        let inputs=args.iter().map(String::as_str).collect::<Vec<_>>();
        for (flag,authored_data) in [(16,Scope::Live),(32,Scope::NativeView)] {
            let scope=super::Scope{authored_data,..Default::default()};
            let js=lower_checked(&plan,code,&scope,Some(&mut vec![]),&mut false,None).map(|entry|entry.js);
            emit(dst,"group",flag,&inputs,js);
        }
        let layout=layout_words(&plan,code,Default::default()).map(|words|words.into_iter()
            .map(|w|format!("{}:{}:{};",w.name,w.range.start,w.range.end)).collect::<String>());
        emit(dst,"group",48,&inputs,layout);
    }
}

#[cfg(test)]
pub(super) fn harvest_paint(plan:&Plan) {
    use super::web_harvest::emit;
    let file=std::path::PathBuf::from(std::env::var("EXPR_VECTORS").unwrap()).with_extension("paint.tsv");
    let mut programs=std::fs::File::create(file.with_extension("").with_extension("program.tsv")).unwrap();
    let mut out=std::fs::File::create(file).unwrap();
    let width="exact-slider-thumb-size";
    let color="exact-slider-track-color";
    let mut samples=vec![
        vec![],vec!["n","0","yes"],vec![width,"2","x"],vec![width,"1",""],
        vec![width,"0","1",width,"0","1",color,"0","#987654",width,"0","0"],
        vec![width,"0","1",width,"0","bad"],vec![width,"0","1","x","0","abc"],
        vec!["x","0","abc",width,"0","bad"],vec!["a","2","x",width,"0","14px"],
        vec![width,"0","\0"],vec![color,"0","#ff0000","exact-swatch-radius","0","19px"],
        vec!["exact-selection-background","0","blue",color,"0","#12345678"],
    ];
    for &(_,key,property) in contract_lower::dataset::PAINT_PARTS {
        let values:&[&str]=match property {
            "background-color"=>&["#face02","#aabb00FF","#fff","#001122z0","red"],
            "transition"=>&["box-shadow 0.2s ease","box-shadow 200ms ease-in 20ms","color 1s","box-shadow 1s, opacity 2s","<"],
            "box-shadow"=>&["0 0 0 2px #ff0000","none","bad","0px 8px 4px #abcdef","\n","\\"],
            "backdrop-filter"=>&["blur(.1px)","blur(64px)","blur(64.1px)","blur(1.px)","abc"],
            _=>&["0","65535","65536","1px","001px","px","-1","bad"],
        };
        for value in values { samples.push(vec![key,"0",value]); }
    }
    for fields in samples {
        use exact_plan::{asm::Asm,builder::PlanBuilder};
        let mut builder=PlanBuilder::new(0,1);
        let mut asm=Asm::new();
        for field in fields.chunks_exact(3) {
            asm.str(builder.str(field[0]));
            match field[1] {
                "0"=>asm.str(builder.str(field[2])),
                "1"=>asm.simple(Opcode::None),
                _=>asm.load_param(0),
            };
        }
        asm.native_props((fields.len()/3) as u32);
        let code=builder.code(asm);
        let compiled=builder.finish().unwrap();
        let current=Plan::new(&compiled);
        let mut args=vec![current.code(code).iter().map(|b|format!("{b:02x}")).collect::<String>()];
        for op in exact_plan::bytecode::instructions(current.code(code)).flatten() {
            args.push(if op.op==Opcode::Str {current.str(exact_plan::StrId(op.args[0] as u32)).into()}else{String::new()});
        }
        let scope=super::Scope{authored_data:Scope::Live,..Default::default()};
        let result=lower_checked(&current,code,&scope,None,&mut false,None).map(|entry|entry.js);
        let saved=current.facts.part_rules.borrow();
        let args=args.iter().map(String::as_str).collect::<Vec<_>>();
        emit(&mut programs,"program",saved.len() as u64,&args,result);
        for rule in saved.iter() { emit(&mut programs,"rule",0,&[],Ok(rule.clone())); }

        plan.facts.part_rules.borrow_mut().clear();
        let mut pairs=Vec::new();
        for field in fields.chunks_exact(3) {
            pairs.push(known(Value::str(field[0])).unwrap());
            pairs.push(match field[1] {
                "1"=>known(Value::NONE).unwrap(),
                "2"=>entry(field[2].into(),false),
                _=>known(Value::str(field[2])).unwrap(),
            });
        }
        let result=lower(plan,pairs).map(|e|e.js);
        let rules=plan.facts.part_rules.borrow();
        emit(&mut out,"paint",rules.len() as u64,&fields,result);
        for rule in rules.iter() { emit(&mut out,"rule",0,&[],Ok(rule.clone())); }
    }
    plan.facts.part_rules.borrow_mut().clear();
}
