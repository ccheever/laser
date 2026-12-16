include!("pixels.in");
include!("paint.in");
include!("fixtures.in");

fn plan(name:&str, plan:&exact_plan::Plan) {
    use exact_apple_tool::selection;
    let mut bindings=Vec::new();
    for b in plan.bindings.iter() {
        bindings.push(b.kind as u8);
        bindings.extend(b.id.to_le_bytes());
        bindings.extend(b.expr.offset.to_le_bytes());
        bindings.extend(b.expr.len.to_le_bytes());
        bindings.push(u8::from(b.written));
    }
    println!("{}",json!(["plan",name,bindings,selection::appearance(plan),
        selection::appearance_effects(plan),selection::style_refusals(plan)]));
}

fn fixtures() {
    for name in ["apple-text","apple-appearance"] {
        plan(name,&contract::compile_path(&root().join(format!("apps/{name}/app.contract"))).unwrap());
    }
    for name in ["paint","hover","hover-button","window","inline","blur"] {
        let source=fs::read_to_string(root().join(format!("apple/tool/tests/appearance/{name}.contract"))).unwrap();
        plan(name,&contract::compile(&source).unwrap());
        if name=="inline" {
            let flat=source.replace("        text \"decoration\" aria-hidden=true\n", "");
            assert_ne!(flat,source);
            plan("flat",&contract::compile(&flat).unwrap());
        }
    }
    for remove in [false,true] {
        plan(if remove {"remove"} else {"change"},&contract::compile(&fixture(remove)).unwrap());
    }
    for (name,source) in SHADOW { plan(name,&contract::compile(source).unwrap()); }
    for (content,_) in SELECTABLE {
        plan(content,&contract::compile(&format!("component App:\n  view:\n    {content}\n")).unwrap());
    }
}

fn plain() {
    a_blank_capture_has_no_plain_paint();
    for channels in [3,4] {
        for (x,y,w,h) in [(0,0,1,1),(1,1,3,3),(0,0,6,4),(5,3,1,1),(3,1,5,5)] {
            let r=Region{x,y,w,h};
            let mut p=Pixels{width:6,height:4,channels,bytes:vec![0;24*channels]};
            let i=((y+h/2)*6+x+w/2)*channels;
            for rgb in [[21,63,106],[21,63,105],[20,63,106],[21,64,106]] {
                p.bytes[i..i+3].copy_from_slice(&rgb);
                println!("{}",json!(["plain",p.bytes,p.width,p.height,channels,x,y,w,h,r.is_presented(&p)]));
            }
        }
    }
}

fn census() {
    let mut baseline=json!({"kinds":{},"restyles":[]});
    let keys=["painted","masks","shapes","bounds","sublayers"];
    for (name,counts) in KINDS {
        for (key,count) in keys.iter().zip(counts) {baseline["kinds"][name]["counts"][*key]=json!(count);}
    }
    for n in [1,8] {
        baseline["restyles"].as_array_mut().unwrap().push(
            json!({"changed":n,"allocated":vec![0;8],"preserved":vec![true;8]}));
    }
    for seed in 0..=29 {
        let mut row=baseline.clone();
        if seed<20 {
            let c=&mut row["kinds"][KINDS[seed].0]["counts"];
            c[keys[seed%5]]=json!(99);
        } else if seed<23 {
            for r in row["restyles"].as_array_mut().unwrap(){
                match seed {20=>r["changed"]=json!(2),21=>r["allocated"][7]=json!(1),_=>r["preserved"][0]=json!(false)}
            }
        } else if seed==23 {
            for i in [0,2,4] {row["kinds"][KINDS[i].0]["counts"]["sublayers"]=json!(9);}
        } else if seed==24 {row=json!({});}
        if seed==26 {row["restyles"][0]["allocated"]=json!(vec![0;9]);}
        if seed==27 {row["restyles"][1]["preserved"]=json!(vec![true;9]);}
        if seed==28 {row["restyles"][0]["allocated"]=json!(vec![0;7]);}
        if seed==29 {row["restyles"][1]["preserved"]=json!(vec![true;7]);}
        let mut fields=vec![];
        let mut readings=0;
        for (name,_) in KINDS {
            let c=&row["kinds"][name]["counts"];
            for key in keys {fields.push(c[key].as_u64().and_then(|n|u8::try_from(n).ok()).unwrap_or(255));}
        }
        for i in 0..2 {
            let r=&row["restyles"][i];
            fields.push(r["changed"].as_u64().and_then(|v|u8::try_from(v).ok()).unwrap_or(255));
            for key in ["allocated","preserved"] {
                let a=&r[key];
                fields.push(a.as_array().map_or(255,|v|u8::try_from(v.len()).unwrap_or(255)));
                for j in 0..8 {
                    let value=if key=="allocated" {a[j].as_u64()} else {a[j].as_bool().map(u64::from)};
                    fields.push(value.and_then(|v|u8::try_from(v).ok()).unwrap_or(255));
                }
            }
        }
        let failures=violations(&row);
        for failure in &failures {
            let bit=KINDS.iter().position(|(k,_)|failure.starts_with(&format!("{k}:")))
                .unwrap_or(if failure.starts_with("1 restyles:"){20}else{21});
            readings|=1<<bit;
        }
        println!("{}",json!(["census",fields,readings,failures]));
    }
}
