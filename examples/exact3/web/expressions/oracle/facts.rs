fn facts(dst:&mut std::fs::File, plan:&Plan) {
    use exact_plan::bytecode::Instruction;
    for &op in Opcode::ALL.iter() {
        let mut ids=vec![0];
        if op==Opcode::Call { ids=Stdlib::ALL.iter().map(|&f|f as u64).collect(); }
        if op==Opcode::List { ids.extend([1,2,3]); }
        for id in ids {
            let i=Instruction{op,pc:0,args:[id,0,0],number:0.};
            let mut output=String::new();
            printer::page_budget(&[i],&mut output);
            let runtime=runtime_op(&i);
            let ordered=op!=Opcode::LoadDerive && printer::ordered_instruction(plan,&i);
            let refuses=op!=Opcode::LoadDerive && printer::can_refuse(plan,&i);
            let optional=op==Opcode::Call && printer::optional_result(Stdlib::from_wire(id as u8).unwrap());
            let checked=op==Opcode::Call && call_can_refuse(Stdlib::from_wire(id as u8).unwrap());
            let bits=runtime as u8 + 2*printer::joins_strings(&i) as u8 + 4*ordered as u8 +
                8*refuses as u8 + 16*optional as u8;
            emit(dst,"policy",op as u64+256*id+65536*checked as u64,&[],Ok(format!("{}{output}",char::from(bits))));
        }
    }
    let mut scope=Scope::default();
    let mut names=vec![];
    for (v,x) in [(None,None),(Some("outer"),Some("i")),(None,None),(Some("é"),None)] {
        if scope.frames.len()>0 || v.is_some() {
            scope=scope.with(v.map(str::to_owned),x.map(str::to_owned),false);
            names.extend([v.unwrap_or(""),x.unwrap_or("")]);
        }
        for shift in 0..=scope.frames.len() {
            let mut shifted=scope.clone();
            shifted.shift=shift as u32;
            let tag=shift as u64*256;
            emit(dst,"scope",tag+2,&names,Ok(shifted.values(plan).join(",")));
            for joined in [false,true] {
                let tag=tag+16*joined as u64;
                emit(dst,"scope",tag,&names,Ok(shifted.next(joined)));
                for depth in 0..=scope.frames.len() as u64 {
                    emit(dst,"scope",tag+1+(depth<<16),&names,shifted.item(depth,joined).ok_or_else(String::new));
                }
            }
        }
    }
}

fn page_cases(dst:&mut std::fs::File, plan:&Plan) {
    for &f in Stdlib::ALL.iter().filter(|&&f|exact_plan::bytecode::stdlib_list_stepped(f)) {
        let names=&["x","(y+1)","z"][..f.arity() as usize];
        let mut stack=names.iter().map(|s|entry(s.to_string(),false)).collect();
        let mut trap=false;
        let output=printer::call(plan,&mut stack,f as u32,&mut trap,false,true,None).unwrap();
        assert!(trap);
        emit(dst,"stepped",f as u64,names,Ok(output.js));
    }
}

fn arguments(dst:&mut std::fs::File) {
    let compiled=contract::compile(r#"component App:
  state count = 1
  action reset:
    count = 0
  action update(first: number):
    count = first
  action sum(first: number, second: number):
    count = first + second
  view:
    column:
      button press=reset:
        text "reset"
      button press=update(count):
        text "update"
      button press=update(count / count):
        text "divide"
      button press=sum(count, 2):
        text "pair"
      button press=sum(count * count, count + 1):
        text "both"
      button press=sum(count, 3 / count):
        text "second"
"#).unwrap();
    let plan=Plan::new(&compiled);
    let scope=Scope {ordered:true,..Default::default()};
    for h in plan.view_handlers() {
        let mut census=crate::census::Census::default();
        let body="go(p0);";
        let mut values=vec![body.to_owned()];
        for (arg,param) in h.args.iter().zip(plan.action(h.action).params.iter()) {
            let code=plan.arg(arg).expr;
            let param=plan.param(param);
            let flags=crate::active::numeric(&plan,param.ty) as u8+2*guarded(&plan,Some(code)) as u8;
            values.push(plan.str(param.name).to_string());
            values.push(census.expression(&plan,code,&scope,"arguments"));
            values.push(flags.to_string());
        }
        let expected=event_arguments(&plan,&mut census,&scope,&h,"arguments",body.into());
        emit(dst,"arguments",0,&values.iter().map(String::as_str).collect::<Vec<_>>(),Ok(expected));
    }
}
