
#[test]
fn web_expressions_controls() {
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
    let hook="row.decode(parsed)";
    assert_eq!(k::wire(7,hook),crate::number_rows::wire(&p,hook.into(),true));
    assert_eq!(k::write(|d|k::web_dataset_text(1,false,1,&[],d).unwrap()),scalar::text(&Value::Bool(true)).unwrap());
    assert_eq!(k::write(|d|k::web_expr_finite_helper(true,d).unwrap()).unwrap(),finite_helper(&p));
    let c=crate::census::Census::default();
    let mask=1<<Helper::Parsed as u32;
    let h=p.facts.expr_helpers.get().definitions(p.facts.development,false).unwrap();
    assert_eq!(k::write(|d|k::web_lower_definitions(mask,p.facts.development,false,d).unwrap()).unwrap(),h);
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
