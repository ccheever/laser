// Compiled only in the reference harness. All expected strings and refusals
// come from the original crate, its plan decoder, and its serde_json version.
#[test]
fn web_expressions_generated() {
    use expr_k as k;
    use exact_plan::{asm::Asm, builder::PlanBuilder, ResourcesId};
    use std::collections::BTreeMap;
    let seed=0x20371212u64;
    let mut x=seed;
    let mut next=|| {
        x^=x<<13;
        x^=x>>7;
        x^=x<<17;
        x
    };
    let mut dst=vec![0;65536];
    let mut scratch=vec![0;65536];
    let mut meta=[0;3];
    let mut counts=BTreeMap::<&str,usize>::new();
    let fixture=include_str!("number_rows_tests.rs").split_once("contract::compile(").unwrap().1
        .split_once(").unwrap()").unwrap().0;
    let full=contract::compile(&serde_json::from_str::<String>(fixture).unwrap()).unwrap();
    let wired=Plan::new(&full);
    Helper::Parsed.require(&wired);
    let plain=Plan::new(&full);
    let census=crate::census::Census::default();
    let head=crate::head::helper(&plain,&census);
    let encoder=crate::routes::encoder(&plain,false);
    let helpers=wired.facts.expr_helpers.get().definitions(wired.facts.development,false).unwrap();
    assert!(!helpers.is_empty());
    let mut with_helpers=0usize;
    let mut tag_depth=[[0usize;3];8];
    let mut wire_tags=[0usize;8];
    let mut arg_bytes=vec![];
    let args=["{1}","é","", "🙂"];
    for v in args {
        arg_bytes.extend_from_slice(&(v.len() as u32).to_le_bytes());
        arg_bytes.extend_from_slice(v.as_bytes());
    }
    let tokens=["", "x", "{", "}", "{{1}", "{0}", "{+02}", "{0001}", "{9}", "{18446744073709551615}",
        "{18446744073709551616}", "é", "{3}", "{-1}", "{0{1}", "\n","\0","\r","\\","<!--","-->","\u{2028}"];
    let quoted=[r#""""#,r#""a""#,r#""\u0061""#,r#""\ud800""#,r#""\ud800\udfff""#,r#""\uDC00""#,
        r#""a\u0000b""#,r#""\t\n\r\f\b\\\/\"""#,r#""é""#,r#""峰""#,r#""</script>-->""#,
        r#""\u2028\u2029""#,"null","[]","{}","0","false","[[[[]]]]",r#""\u12""#];
    let mut progress=0;
    while progress<1_000_000 {
        let mut builder=PlanBuilder::new(0,1);
        let mut cases=Vec::new();
        for _ in 0..1000 {
            let r=next();
            let mut a=Asm::new();
            a.load_param(r as u16);
            for j in 0..(r>>16)%4 {
                a.load_param((r>>(17+j*8)) as u16);
                a.simple([Opcode::Add,Opcode::Sub,Opcode::Mul,Opcode::Div,Opcode::Rem][next() as usize%5]);
            }
            if r&128!=0 { a.simple(Opcode::Neg); }
            let mut b=Asm::new();
            if r&1==0 {b.pending_resource(ResourcesId(r as u32));}
            else {b.failed_resource(ResourcesId(r as u32));}
            if r&2!=0 {b.call(Stdlib::ToString);}
            if r&4!=0 {b.simple(Opcode::Not);}
            cases.push((builder.code(a),builder.code(b)));
        }
        let built=builder.finish().unwrap();
        let plan=Plan::new(&built);
        for (code,status) in cases {
            let r=next();
            let bytes=plan.code(code);
            let want=expr(&plan,code).unwrap();
            let n=k::web_expr_read(bytes,&[],&[],0,0,&mut scratch,&mut meta,&mut dst).unwrap();
            assert_eq!(n,want.len() as i64,"read {bytes:?} {want:?}");
            assert_eq!(&dst[..n as usize],want.as_bytes(),"read {bytes:?}");
            *counts.entry("web_expr_read").or_default()+=1;
            let mut facts=vec![];
            let mut expected=vec![];
            for (idx,i) in instructions(bytes).enumerate() {
                let i=i.unwrap();
                let reason=if r&(1<<idx)==0 {0} else {idx as u32+1};
                facts.extend([i.pc as u32,0,0,0,0,0,0,reason]);
                if reason!=0 {expected.extend([reason,if i.op==Opcode::Command {i.pc as u32+1} else {0}]);}
            }
            let mut errors=vec![0;expected.len()];
            assert_eq!(k::web_expr_errors(bytes,&facts,&mut errors).unwrap(),(expected.len()/2) as i64,
                "error rows {bytes:?} {facts:?}");
            assert_eq!(errors,expected,"error rows {bytes:?} {facts:?}");
            *counts.entry("web_expr_errors").or_default()+=1;
            let mut marks=[0];
            let mask=i64::from(instructions(bytes).any(|i|runtime_op(&i.unwrap())));
            assert_eq!(k::web_dataset_walk(bytes,&[0,bytes.len() as u32],1,0,&[1],false,&mut marks).unwrap(),
                mask,"walk {bytes:?}");
            assert_eq!(marks,[1]);
            *counts.entry("web_dataset_walk").or_default()+=1;
            let actual=k::web_dataset_plan(0,0,0,bytes,&[],&[],&[],&[],&[],&[],&[],
                &[],&[],&[],&[],&[],&[bytes.len() as u64],&mut [0],&mut [],&mut [],&mut [0;4],&mut [0;96]).unwrap();
            assert_eq!(actual,mask,"plan walk {bytes:?}");
            *counts.entry("web_dataset_plan").or_default()+=1;
            let bytes=plan.code(status);
            assert_eq!(k::web_dataset_status(bytes).unwrap(),dataset::oracle_status(&plan,status),"status {bytes:?}");
            *counts.entry("web_dataset_status").or_default()+=1;
            let mut stream=bytes.to_vec();
            if r&3!=0 {
                stream[0]=progress as u8;
                if r&4!=0 {stream.truncate((r as usize>>8)%(stream.len()+1));}
                else {stream.extend_from_slice(&r.to_le_bytes());}
            }
            let mut mask=0;
            for i in instructions(&stream) {
                let Ok(i)=i else {mask=-3;break};
                if runtime_op(&i) {mask|=1;}
                if matches!(i.op,Opcode::PendingResource|Opcode::FailedResource|Opcode::FailureResource|
                    Opcode::CurrentResource|Opcode::HasMoreResource|Opcode::CappedResource|Opcode::PendingMoreResource|
                    Opcode::FailedMoreResource|Opcode::FailureMoreResource) {mask|=2;}
            }
            assert_eq!(k::web_dataset_reads(&stream).unwrap(),mask,"reads {stream:?}");
            *counts.entry("web_dataset_reads").or_default()+=1;
            let mut s=String::new();
            for _ in 0..r%10 {s.push_str(tokens[next() as usize%tokens.len()]);}
            if progress%100000==0 {s.push_str(&"{0}".repeat(2048));}
            let want=print(&s,&args);
            let n=k::web_expr_print(s.as_bytes(),&arg_bytes,&mut dst).unwrap();
            assert_eq!(n,want.len() as i64,"template {s:?}");
            assert_eq!(&dst[..n as usize],want.as_bytes(),"template {s:?}");
            *counts.entry("web_expr_print").or_default()+=1;
            let text=format!("{SCRIPT_START}{s}");
            let (owner,defs)=(&wired,helpers.as_str());
            let want=script(owner,text.clone(),false,false,&census).unwrap();
            let n=k::web_expr_script(text.as_bytes(),head.as_bytes(),defs.as_bytes(),encoder.as_bytes(),&mut dst).unwrap();
            assert_eq!(n,want.len() as i64,"script {text:?}");
            assert_eq!(&dst[..n as usize],want.as_bytes(),"script {text:?}");
            with_helpers+=usize::from(!defs.is_empty());
            *counts.entry("web_expr_script").or_default()+=1;
            let tx=r&16!=0;
            let anchor=if tx {"row.decode(parsed)"} else {"value=resource.decode(parsed)"};
            let input=format!("{s}{}{}{}",anchor.repeat((r as usize>>8)%3),r,&anchor[..r as usize%anchor.len()]);
            let owner=if r&32!=0 {&wired} else {&plain};
            let flags=(if r&32!=0 {3} else {2}) | (tx as u32)<<2;
            let want=crate::number_rows::wire(owner,input.clone(),tx);
            assert_eq!(k::wire(flags,&input),want,"hook {input:?}");
            *counts.entry("web_number_rows").or_default()+=1;
            // Generate a leaf, then wrap it as the plan does. The ABI
            // unwraps at most one Some, so all deeper cases arrive as tag 7.
            let leaf=progress%8;
            let depth=progress/8%3;
            let value=match leaf {
                0=>Value::Unit, 1=>Value::Bool(r&1!=0),
                2=>Value::Number(f64::from_bits(r)), 3=>Value::str(&s),
                4=>Value::list(vec![Value::Bool(true)]), 5=>Value::record(vec![]),
                6=>Value::NONE, _=>Value::some(Value::NONE),
            };
            let value=(0..depth).fold(value,|v,_|Value::some(v));
            let (wrapped,raw)=match &value {Value::Option(Some(inner))=>(true,&**inner),v=>(false,v)};
            let (tag,bits,input)=match raw {
                Value::Unit=>(0,0,""), Value::Bool(b)=>(1,*b as u64,""),
                Value::Number(n)=>(2,n.to_bits(),""),exact_plan::str_value!()=>(3,0,raw.as_str().unwrap()),
                Value::List(_)=>(4,0,""), Value::Record(_)=>(5,0,""),
                Value::Option(None)=>(6,0,""), Value::Option(Some(_))=>(7,0,""),
            };
            let n=k::web_dataset_text(tag,wrapped,bits,input.as_bytes(),&mut dst).unwrap();
            match scalar::text(&value) {
                Some(Some(v))=>{
                    assert_eq!(n,v.len() as i64,"scalar {leaf} {depth} {bits:x} {s:?}");
                    assert_eq!(&dst[..n as usize],v.as_bytes(),"scalar {leaf} {depth} {bits:x} {s:?}");
                }
                Some(None)=>assert_eq!(n,-4,"omit {leaf} {depth}"),
                None=>assert_eq!(n,-5,"invalid {leaf} {depth} {s:?}"),
            }
            tag_depth[leaf as usize][depth as usize]+=1;
            wire_tags[tag as usize]+=1;
            *counts.entry("web_dataset_text").or_default()+=1;
            let keys=["exact","exact-a","exact-gesture","exact-selection-color","exact-scrollbar-color",
                "exact-selection-background","exact-slider-thumb-size","bitmap","head-title","accept","symbol-",
                "alpha","alpha-b","a--b","z9","foo","-", "", "é", "color"];
            let base=keys[next() as usize%keys.len()];
            let name=match r%4 {
                0=>base.to_string(),1=>format!("{base}-a{r}"),2=>format!("{base}{s}"),_=>format!("{base}{r}")
            };
            let key=name.as_str();
            let color=contract_lower::part_colors::property(key).is_some();
            let kind=if !contract_lower::dataset::is_word(key){3}
                else if key!="exact-gesture" && crate::projection::props::data_name(key).is_err(){4}
                else if color{1}
                else if contract_lower::dataset::PAINT_PARTS.iter().any(|&(_,k,_)|k==key){2}
                else{0};
            assert_eq!(k::web_dataset_word(key.as_bytes()).unwrap(),kind,"key {key:?}");
            *counts.entry("web_dataset_word").or_default()+=1;
            let tag=contract_lower::part_colors::COLORS.iter().position(|&(_,k,_)|k==key).map_or(0,|i|i+1);
            assert_eq!(k::web_dataset_color(key.as_bytes()).unwrap(),tag as u32,"color {key:?}");
            *counts.entry("web_dataset_color").or_default()+=1;
            let key=if r&1==0 { "exact-scrollbar-color" }else{key};
            let mut value=vec![if r&4==0 {Opcode::Str as u8} else {progress as u8}];
            value.extend_from_slice(&(r as u32).to_le_bytes());
            if r&16!=0 {value.push(Opcode::Return as u8);}
            if r&32!=0 {value.truncate(r as usize%5);}
            let mut pool=key.as_bytes().to_vec();
            pool.extend_from_slice(b"suffix");
            let mut scan=value.clone();
            if r&8==0 {
                scan=vec![Opcode::Str as u8,0,0,0,0];
                scan.extend_from_slice(&value);
            }
            let has=instructions(&scan).flatten().any(|i| i.op==Opcode::Str && i.args[0]==0 &&
                contract_lower::part_colors::property(key).is_some());
            assert_eq!(k::web_dataset_has_colors(&scan,&[0,key.len() as u32],&pool).unwrap(),has,
                "color scan {scan:?} {key:?}");
            *counts.entry("web_dataset_has_colors").or_default()+=1;
            let mut ops=instructions(&value);
            let expected=if contract_lower::part_colors::property(key).is_none() {-4}
                else {ops.next().and_then(Result::ok).filter(|i|i.op==Opcode::Str && ops.next().is_none())
                    .map_or(-5,|i|i.args[0] as i64)};
            assert_eq!(k::web_dataset_color_value(format!("data-{key}").as_bytes(),&value).unwrap(),expected,
                "color value {key:?} {value:?}");
            *counts.entry("web_dataset_color_value").or_default()+=1;
            let mut map=String::from(" \t{\r\n");
            for j in 0..r%5 {
                if j!=0 {map.push_str(", ");}
                map.push_str(quoted[next() as usize%quoted.len()]);
                map.push_str(" : ");
                if j==0 && r&1==0 { map.push_str(&serde_json::to_string(&s).unwrap()); }
                else {map.push_str(quoted[next() as usize%quoted.len()]);}
            }
            map.push('}');
            let mut input=map.into_bytes();
            match r%16 {
                0=>input.push(b'!'),
                1=>{let i=next() as usize%input.len();input[i]=progress as u8;}
                2=>input.truncate(next() as usize%input.len()),
                _=>{}
            }
            let n=k::web_dataset_constant(true,false,&input,&mut scratch,&mut meta,&mut dst).unwrap();
            let mut decoded=vec![0;input.len()];
            let mut spans=[0;32];
            let count=k::web_dataset_pairs(&input,&mut decoded,&mut spans).unwrap();
            match std::str::from_utf8(&input) {
                Err(_)=>assert_eq!((n,count),(-2,-2),"UTF-8 {input:?}"),
                Ok(raw)=>match serde_json::from_str::<BTreeMap<String,String>>(raw) {
                    Err(_)=>assert_eq!((n,count),(-9,-9),"fallback {raw:?}"),
                    Ok(map)=>{
                        assert_eq!(count,map.len() as i64,"pairs {input:?}");
                        let view=|i:u32,n:u32| &decoded[i as usize..(i+n) as usize];
                        for ((a,b),v) in map.iter().zip(spans.chunks_exact(4)) {
                            assert_eq!(view(v[0],v[1]),a.as_bytes(),"key {input:?}");
                            assert_eq!(view(v[2],v[3]),b.as_bytes(),"value {input:?}");
                        }
                        let fields=map.into_iter().map(|(a,b)|format!("{}:{}",quote(&a),quote(&b))).collect::<Vec<_>>();
                        let want=format!("({{{}}})",fields.join(","));
                        assert_eq!(n,want.len() as i64,"map {raw:?} {want:?}");
                        assert_eq!(&dst[..n as usize],want.as_bytes(),"map {raw:?}");
                    }
                }
            }
            *counts.entry("web_dataset_pairs").or_default()+=1;
            *counts.entry("web_dataset_constant").or_default()+=1;
            progress+=1;
        }
    }
    let compared=dataset::compare_paint(&plain,seed,1_000_000);
    for (name,n) in ["web_dataset_collect","web_dataset_program"].into_iter().zip(compared) {counts.insert(name,n);}
    assert!(tag_depth.iter().flatten().all(|&n|n>0));
    assert_eq!(with_helpers,counts["web_expr_script"]);
    assert!(wire_tags.iter().all(|&n|n>0));
    std::fs::write(std::env::var("EXPR_COUNTS").unwrap(),
        serde_json::to_vec(&serde_json::json!({"seed":seed,"counts":counts,"nonempty_helpers":with_helpers,"leaf_by_wrapper_depth":tag_depth,"dataset_wire_tags":wire_tags})).unwrap()).unwrap();
}
