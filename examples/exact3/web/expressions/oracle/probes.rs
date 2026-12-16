
#[test]
fn web_expressions_controls() {
    dataset::compare_folded_width();
    compare_inputs();
    use expr_k as k;
    let fixture=include_str!("number_rows_tests.rs").split_once("contract::compile(").unwrap().1
        .split_once(").unwrap()").unwrap().0;
    let full=contract::compile(&serde_json::from_str::<String>(fixture).unwrap()).unwrap();
    let p=Plan::new(&full);
    dataset::compare_paint(&p,0x20371212,256);
    Helper::Parsed.require(&p);
    p.facts.expr_finite.set(true);
    let scope=Scope::default().with(Some("v".into()),None,false).in_region(2);
    let region=exact_plan::RegionsId(2);
    assert_eq!(k::web_expr_frames(&[1,0,0,3],0,1,0,1,3).unwrap(),i64::from(scope.only_item_frame(region)));
    for tx in [false,true] {
        let hook=if tx {"row.decode(parsed)"} else {"value=resource.decode(parsed)"};
        for count in 0..=2 {
            for offset in 0..48 {
                let src=format!("{}{}{}","é".repeat(offset),hook.repeat(count),"🙂".repeat(30));
                let want=crate::number_rows::wire(&p,src.clone(),tx);
                assert_eq!(k::wire_parts(if tx {7}else{3},&src,48),want,"hook {tx} {src:?}");
            }
        }
    }
    let big="🙂".repeat((1<<18)+7);
    assert_eq!(k::scalar_text(3,false,0,&big),scalar::text(&Value::str(&big)));
    let nul=format!("{big}\0");
    assert_eq!(k::scalar_text(3,false,0,&nul),scalar::text(&Value::str(&nul)));
    let input=format!("{big}row.decode(parsed)");
    assert_eq!(k::wire(7,&input),crate::number_rows::wire(&p,input.clone(),true));
    assert_eq!(k::grow(1<<31),u32::MAX as usize);
    let raw=br#"{"z":"old","a":"v","z":"\u0041"}"#;
    let expected=serde_json::from_slice::<std::collections::BTreeMap<String,String>>(raw).unwrap();
    let mut buf=[0;64];
    let mut spans=[0;8];
    let n=k::web_dataset_pairs(raw,&mut buf,&mut spans).unwrap();
    assert_eq!(n,expected.len() as i64);
    let read=|i:u32,len:u32| &buf[i as usize..(i+len) as usize];
    for ((key,value),r) in expected.iter().zip(spans.chunks_exact(4)) {
        assert_eq!(key.as_bytes(),read(r[0],r[1]));
        assert_eq!(value.as_bytes(),read(r[2],r[3]));
    }
    let hook="row.decode(parsed)";
    assert_eq!(k::wire(7,hook),crate::number_rows::wire(&p,hook.into(),true));
    assert_eq!(k::write(|d|k::web_dataset_text(1,false,1,&[],d).unwrap()),scalar::text(&Value::Bool(true)).unwrap());
    assert_eq!(k::write(|d|k::web_expr_finite_helper(true,d).unwrap()).unwrap(),finite_helper(&p));
    let c=crate::census::Census::default();
    let mask=1<<Helper::Parsed as u32;
    let h=p.facts.expr_helpers.get().definitions(p.facts.development,false).unwrap();
    assert_eq!(k::write(|d|k::web_lower_definitions(mask,p.facts.development,false,d).unwrap()).unwrap(),h);
    for suffix in ["","é🙂",big.as_str()] {
        let input=format!("{SCRIPT_START}{suffix}");
        let head=crate::head::helper(&p,&c);
        let enc=crate::routes::encoder(&p,false);
        let expected=script(&p,input.clone(),false,false,&c).unwrap();
        assert_eq!(k::insert_parts([&input,&head,&h,enc],48),expected);
        assert_eq!(k::insert(&input,&head,&h,enc),expected);
    }
    assert_eq!(k::write(|d|k::web_expr_script(SCRIPT_START.as_bytes(),crate::head::helper(&p,&c).as_bytes(),
        h.as_bytes(),crate::routes::encoder(&p,false).as_bytes(),d).unwrap()).unwrap(),
        script(&p,SCRIPT_START.into(),false,false,&c).unwrap());
    assert_eq!(k::write(|d|k::web_dataset_definitions(d).unwrap()).unwrap(),dataset::definitions());
    assert_eq!(k::write(|d|k::web_expr_literal(3,false,0,b"<",d).unwrap()),literal(&Value::str("<")));
    assert_eq!(k::write(|d|k::web_expr_print(b"{0}",b"\x01\0\0\0a",d).unwrap()).unwrap(),print("{0}",&["a"]));
    assert_eq!(k::write(|d|k::web_expr_conditional(b"t",b"y",b"n",d).unwrap()).unwrap(),conditional("t","y","n"));
    assert_eq!(k::web_expr_arity(Opcode::Add as u32).unwrap() as usize,primitive_arity(Opcode::Add).unwrap());
    assert_eq!(k::write(|d|k::web_expr_primitive(Opcode::Add as u32,true,b"x",b"y",d).unwrap()).unwrap(),
        primitive(Opcode::Add,&["x","y"],true));
    assert_eq!(k::write(|d|k::web_expr_page(Opcode::CurrentResource as u32,23,d).unwrap()),page_read(Opcode::CurrentResource,23));
    let Disposition::Lowered(form)=opcode(Opcode::Add) else {unreachable!()};
    assert_eq!(k::write(|d|k::web_expr_disposition(Opcode::Add as u32,d).unwrap()).unwrap(),format!("\0{form}"));
    let mut expected=[entry("y".into(),true)];
    merge_entries(&mut expected,vec![entry("x".into(),false)],&entry("t".into(),true),None).unwrap();
    assert_eq!(k::write(|d|k::web_expr_merge(b"t",b"x",b"y",b"",0,0,1,false,&mut [0;3],d).unwrap()).unwrap(),expected[0].js);
    let mut budget=String::new();
    let op=exact_plan::bytecode::Instruction{op:Opcode::Map,pc:0,args:[0;3],number:0.};
    printer::page_budget(&[op],&mut budget);
    assert_eq!(k::write(|d|k::web_expr_budget(true,false,d).unwrap()).unwrap(),budget);
    assert_eq!(k::web_expr_schedule(1,&[op.op as u32,0,0]).unwrap(),1+8*i64::from(!budget.is_empty()));
    let mut a=exact_plan::asm::Asm::new();
    a.load_param(5);
    let mut b=exact_plan::builder::PlanBuilder::new(0,1);
    let code=b.code(a);
    let compiled=b.finish().unwrap();
    let p=Plan::new(&compiled);
    let js=expr(&p,code).unwrap();
    assert_eq!(k::web_dataset_walk(p.code(code),&[0,code.len],1,0,&[1],false,&mut [0]).unwrap(),
        i64::from(crate::active::walk(&p,vec![code]).iter().any(runtime_op)));
    for (id,&(_,key,_)) in contract_lower::part_colors::COLORS.iter().enumerate() {
        assert_eq!(k::web_dataset_color(key.as_bytes()).unwrap() as usize,id+1);
        let mut a=exact_plan::asm::Asm::new();
        a.str(exact_plan::StrId(27));
        let v=a.finish();
        let id=instructions(&v).next().unwrap().unwrap().args[0];
        assert_eq!(k::web_dataset_color_value(format!("data-{key}").as_bytes(),&v[..v.len()-1]).unwrap(),id as i64);
    }
    let mut a=exact_plan::asm::Asm::new();
    a.failed_resource(exact_plan::ResourcesId(0)).call(Stdlib::ToString);
    let mut b=exact_plan::builder::PlanBuilder::new(0,1);
    let status=b.code(a);
    let built=b.finish().unwrap();
    let plan=Plan::new(&built);
    assert_eq!(k::web_dataset_status(plan.code(status)).unwrap(),dataset::oracle_status(&plan,status));
    assert_eq!(k::write(|d|k::web_expr_finish(0,1,false,false,&[],b"p5",&mut [0],d).unwrap()).unwrap(),js);
    assert_eq!(k::write(|d|k::web_expr_read(p.code(code),&[],&[],0,0,&mut [0;16],&mut [0;3],d).unwrap()).unwrap(),js);
}

#[path = "shared_plan_view.rs"]
mod shared;

fn compare_inputs() {
    use expr_k as k;
    use exact_kernel_style::PropId;
    let source=r#"type Row = {
  id: string,
}
source load() -> Row[]:
  url "https://expr.example/rows"
component App:
  state count = 1
  resource rows = load() as shape Row[] else empty()
  action change:
    count = 2
  view:
    column:
      button press=change:
        text "Change"
      section data-word=count
"#;
    let compiled=contract::compile(source).unwrap();
    let p=Plan::new(&compiled);
    let v=shared::view(&p);
    let c=shared::code(&p);
    let baked=shared::baked(p.regions.len(),p.baked_arms().iter().map(|(r,&i)|(r.0 as usize,i)));
    let query=|mode,key| k::web_dataset_plan(mode,key,c.router,&p.code,
        &v.nodes,&v.regions,&v.arms,&v.bindings,&v.handlers,&v.actions,&baked,
        &c.derives,&c.args,&c.pages,&c.resources,&c.init,&[],
        &mut [0;128],&mut [0;128],&mut [0;128],&mut [0;256],&mut [0;4096]).unwrap();
    let guarded=dataset::guarded_dataset_resources(&p);
    assert!(guarded);
    assert_eq!(query(1,PropId::Dataset as u32),i64::from(guarded));
    assert_eq!(k::web_dataset_guarded(1,false,true).unwrap(),guarded);
    let recovery=query(2,PropId::Text as u32);
    let raw=crate::routes::select_template(crate::resource::RUNTIME,"reask",true);
    for input in [raw.as_str(),""] {
        let mut script=String::new();
        let expected=dataset::guard_resource_turn(&p,&mut script,input.into(),true);
        let slots=crate::resource::slots(&p).len() as u32;
        assert_eq!(k::write(|d| k::web_dataset_turn(slots,true,recovery&1!=0,d).unwrap()).unwrap(),script);
        let mut dst=[0;16384];
        let n=k::web_dataset_guard_runtime(input.as_bytes(),1,recovery&1!=0,recovery&2!=0,
            &mut [0;16384],&mut [0;16384],&mut dst).unwrap();
        match expected {
            Ok(s)=>assert_eq!(&dst[..n as usize],s.as_bytes()),
            Err(e)=>assert_eq!(k::write(|d| k::web_dataset_turn_error(n,d).unwrap()).unwrap(),e),
        }
    }
    let mut fields=vec![];
    for word in ["abc","0","text"] {
        fields.extend_from_slice(&(word.len() as u32).to_le_bytes());
        fields.extend_from_slice(word.as_bytes());
    }
    let mut builder=exact_plan::builder::PlanBuilder::new(0,1);
    let mut asm=exact_plan::asm::Asm::new();
    let raw=br#"{"abc":"text"}"#;
    asm.str(builder.str(std::str::from_utf8(raw).unwrap()));
    let literal_code=builder.code(asm);
    let mut a=exact_plan::asm::Asm::new();
    a.str(builder.str("exact-selection-color"));
    let color_code=builder.code(a);
    let mut asm=exact_plan::asm::Asm::new();
    asm.load_item(1);
    let bad=builder.code(asm);
    let compiled=builder.finish().unwrap();
    let plan=Plan::new(&compiled);
    let table=shared::view(&plan);
    let has=instructions(plan.code(color_code)).flatten().any(|i|
        i.op==Opcode::Str && contract_lower::part_colors::property(plan.str(exact_plan::StrId(i.args[0] as u32))).is_some());
    assert_eq!(k::web_dataset_has_colors(plan.code(color_code),&table.strs,&table.text).unwrap(),has);
    let want=dataset::collect_dataset(&plan,literal_code,&Scope::default());
    assert!(want.1.is_empty());
    assert_eq!(k::write(|d| k::web_dataset_constant(false,false,raw,&mut [0;64],&mut [0;2],d).unwrap()).unwrap(),want.0);
    assert_eq!(k::write(|d| k::web_dataset_emit(false,&fields,&mut [0;2],d).unwrap()).unwrap(),want.0);
    assert_eq!(k::web_dataset_word(b"exact-selection-color").unwrap(),
        u32::from(contract_lower::part_colors::property("exact-selection-color").is_some()));
    let field=exact_plan::bytecode::Instruction{pc:0,op:Opcode::Field,args:[1,0,0],number:0.};
    let selected=dataset::project_record(vec![known(Value::NONE).unwrap(),entry("selected".into(),false)],Some(&field)).unwrap();
    let i=k::web_dataset_project(true,1,&[1,0]).unwrap();
    assert_eq!(["first","selected"][i as usize],selected.js);
    let bytes=plan.code(bad);
    let read=crate::active::walk(&plan,vec![bad]).iter().any(runtime_op);
    assert_eq!(k::web_dataset_reads(bytes).unwrap(),i64::from(read));
    assert_eq!(k::web_dataset_runtime(Opcode::LoadItem as u32,1).unwrap(),read);
    let errors=collect_with_sites(&plan,bad,&Scope::default()).1;
    assert_eq!(errors.len(),1);
    let mut rows=vec![];
    for op in instructions(bytes) {
        let i=op.unwrap();
        rows.extend([i.pc as u32,0,0,0,0,0,0,u32::from(i.op==Opcode::LoadItem)]);
    }
    let mut published=[0;2];
    assert_eq!(k::web_expr_errors(bytes,&rows,&mut published).unwrap(),errors.len() as i64);
    assert_eq!(published,[1,errors[0].command_pc.map_or(0,|pc|pc as u32+1)]);
    let scope=Scope::default().with(Some("x".into()),None,false).in_region(2)
        .with(Some("y".into()),None,false).in_region(3);
    plan.facts.flat_view.set(true);
    scope.record_outer_item_read(&plan,1);
    let mut edges=[0;2];
    assert_eq!(k::web_expr_outer_reads(&[3,4],0,1,true,&mut edges).unwrap(),plan.facts.outer_item_reads.borrow().len() as i64);
    assert!(plan.facts.outer_item_reads.borrow().contains(&(exact_plan::RegionsId(edges[0]-1),exact_plan::RegionsId(edges[1]-1))));
    assert_eq!(k::write(|d|k::web_expr_scope(3,0,0,17,&[],d).unwrap()).unwrap(),Scope::default().slot(&plan,0,17));
    let mut stack=vec![entry("x".into(),false)];
    let page=printer::call(&plan,&mut stack,57,&mut false,false,true,None).unwrap();
    assert_eq!(k::write(|d|k::web_expr_page_call(57,b"\x01\0\0\0x",d).unwrap()).unwrap(),page.js);
    let mut dst=[0;64];
    assert_eq!(k::web_expr_policy(Opcode::LoadItem as u32,1,false,&mut dst).unwrap(),1);
    assert_eq!(dst[0],read as u8);
    let h=p.view_handlers().next().unwrap();
    let expected=event_arguments(&p,&mut Default::default(),&Scope::default(),&h,"arguments","go();".into());
    assert_eq!(k::write(|d| k::web_expr_arguments(false,0,b"go();",&[],&mut [0],d).unwrap()).unwrap(),expected);
}
