use exact_plan::Value;

// A caller lends one typed node at a time. Include child order
// separately from the canonical bytes to disambiguate equal children.
fn visit(v:&Value, depth:u64, index:u64, args:&mut Vec<u64>, text:&mut Vec<u8>) {
    let (tag,bits)=match v {
        Value::Number(x)=>(0,x.to_bits()),
        Value::Bool(x)=>(1,u64::from(*x)),
        Value::Unit=>(3,0),
        Value::Option(None)=>(4,0),
        Value::Option(Some(_))=>(5,0),
        Value::List(items)=>(6,items.len() as u64),
        Value::Record(items)=>(7,items.len() as u64),
        _=>{let s=v.as_str().unwrap(); text.extend(s.as_bytes()); (2,s.len() as u64)},
    };
    args.extend([tag|(depth<<8)|(index<<16),bits]);
    match v {
        Value::Option(Some(child))=>visit(child,depth+1,0,args,text),
        Value::List(items)|Value::Record(items)=>{
            for (i,item) in items.iter().enumerate(){visit(item,depth+1,i as u64,args,text);}
        }
        _=>(),
    }
}

pub fn cases() {
    for (i,v) in [
        Value::Number(-0.),Value::Number(f64::from_bits(1)),Value::Number(f64::MAX),
        Value::Number(f64::from_bits(0xfff8000012345678)),Value::Number(f64::NEG_INFINITY),
        Value::Bool(false),Value::Bool(true),Value::str(""),Value::str("x\0é雪😀"),
        Value::str_shared_for_tests("hello"),Value::str("a string longer than the inline limit"),
        Value::Unit,Value::Option(None),Value::some(Value::Unit),
        Value::list(vec![]),Value::record(vec![]),
        Value::list(vec![Value::Number(3.),Value::Bool(false)]),
    ].into_iter().enumerate() {
        let label=format!("pack_values_{}",i/4);
        for mut root in [
            v.clone(),Value::some(v.clone()),Value::record(vec![Value::Unit,v.clone()]),
            Value::list(vec![Value::some(v.clone()),Value::Option(None),v.clone()]),
            Value::record(vec![Value::list(vec![v.clone()]),Value::list(vec![]),v]),
        ] {
            for _ in 0..3 {
                let mut args=Vec::new();
                let mut bytes=Vec::new();
                visit(&root,0,0,&mut args,&mut bytes);
                let end=bytes.len();
                let encoded=root.to_bytes();
                bytes.extend_from_slice(&encoded);
                assert!(args.len()<=48 && bytes.len()<=255);
                super::record_bytes(&label,188,&bytes,&args,&[end as u64],0,&[encoded.len() as u64]);
                let accepted=Value::from_bytes(&encoded).is_ok();
                let name=format!("codec_step_{}",i/4);
                super::record_bytes(&name,231,&bytes,&args,&[end as u64],0,&[accepted as u64]);
                let mut trailing=encoded.clone();
                trailing.push(3);
                for bad in [&encoded[..encoded.len()-1],trailing.as_slice()] {
                    super::record_bytes(&name,231,bad,&[],&[],0,&[Value::from_bytes(bad).is_ok() as u64]);
                }
                root=Value::some(root);
            }
        }
    }
    for depth in [62,63,64,65,66,100] {
        let mut v=Value::Number(-0.);
        for _ in 0..depth {v=Value::some(v);}
        let encoded=v.to_bytes();
        super::record_bytes("codec_step_depth",231,&encoded,&[],&[],0,&[Value::from_bytes(&encoded).is_ok() as u64]);
    }
}

// This straight-line action needs more than 32 string requests.
// Keep the log separate from the compact (one byte length) trace format.
pub fn repeated_reads() {
    let expr=["input.length";40].join(" + ");
    let source=format!(r#"component App:
  state n = 0
  action count(input: string):
    n = {expr}
  view:
    text "ok"
"#);
    let plan=contract::compile(&source).unwrap();
    let links=exact_core_link::dynamic(super::StyleColumn::Web);
    let mut session=exact_core_plan::boot_selected(&plan,1,Default::default(),"/",0.,links).unwrap();
    if let Some(rev)=session.take_revision() {session.acknowledge(rev.epoch).unwrap();}
    let trace=std::env::var_os("CP_TRACE_NUMBERS").is_some();
    if trace {eprintln!("K repeated start");}
    session.action(super::ActionsId(0),&[Value::str("abc")]).unwrap();
    assert_eq!(session.slot(super::SlotsId(0)).unwrap().to_bytes(),Value::Number(120.).to_bytes());
    if trace {eprintln!("K repeated finish");}
}

// A command beyond the bounded interpreter's byte workspace must
// still use Image::command and the declaration guard.
pub fn oversized_command() {
    let plan=contract::compile(r#"component App:
  action show(input: string):
    showModal(input)
  view:
    text "ok"
"#).unwrap();
    let links=exact_core_link::dynamic(super::StyleColumn::Web);
    let mut session=exact_core_plan::boot_selected(&plan,1,Default::default(),"/",0.,links).unwrap();
    if let Some(rev)=session.take_revision() {session.acknowledge(rev.epoch).unwrap();}
    let text="雪".repeat(900);
    let trace=std::env::var_os("CP_TRACE_NUMBERS").is_some();
    if trace {eprintln!("K oversized start");}
    session.action(super::ActionsId(0),&[Value::str(&text)]).unwrap();
    assert_eq!(session.commands().len(),1);
    assert_eq!(session.commands()[0].1[0].as_str(),Some(text.as_str()));
    if trace {eprintln!("K oversized finish");}
    let wide="x".repeat(70000);
    session.restore_commands(vec![("large".to_owned(),vec![Value::str(&wide)])]);
    assert_eq!(session.commands().len(),2);
    assert_eq!(session.commands()[0].1[0].as_str(),Some(wide.as_str()));
    assert_eq!(session.commands()[1].1[0].as_str(),Some(text.as_str()));
}

// Exercise both dispatch paths across the old fixed root loan.
pub fn wide_actions() {
    let tracing=std::env::var_os("CP_TRACE_NUMBERS").is_some();
    for count in [255u32,256,257,513] {
        for mixed in [false,true] {
            let mut source=String::from("component App:\n");
            let target=count-1;
            for i in 0..target {source.push_str(&format!("  state n{i} = 0\n"));}
            let (start,ty,expr)=if mixed {("false","bool","input".to_owned())}else{("1","number",format!("n{target} + input"))};
            source.push_str(&format!("  state n{target} = {start}\n  action bump(input: {ty}):\n    n{target} = {expr}\n  view:\n    text \"ok\"\n"));
            let p=contract::compile(&source).unwrap();
            assert_eq!(p.slots.len(),count as usize);
            let links=exact_core_link::dynamic(super::StyleColumn::Web);
            let mut s=exact_core_plan::boot_selected(&p,1,Default::default(),"/",0.,links).unwrap();
            if let Some(rev)=s.take_revision() {s.acknowledge(rev.epoch).unwrap();}
            let id=super::SlotsId(target);
            let read=|v:&Value| if mixed {u64::from(v.as_bool().unwrap())}else{v.as_number().unwrap().to_bits()};
            let before=read(s.slot(id).unwrap());
            let input=if mixed {Value::Bool(true)}else{Value::Number(42.5)};
            if tracing {eprintln!("K wide begin {count} {}",u8::from(mixed));}
            s.action(super::ActionsId(0),core::slice::from_ref(&input)).unwrap();
            if tracing {eprintln!("K wide end");}
            let after=read(s.slot(id).unwrap());
            let pc=s.last_write_pc(id).unwrap();
            let code=p.code(p.actions[0].body);
            super::record_bytes(&format!("wide_step_{count}_{}",u8::from(mixed)),233,code,&[],
                &[count.into(),mixed.into(),before,read(&input)],0,&[1,u64::from(target)|(u64::from(mixed)<<32),after,pc,mixed.into()]);
        }
    }
}
