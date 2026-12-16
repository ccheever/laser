use crate::vp::{self, flags, emit, k};

fn descriptor(plan:&Plan,row:&exact_plan::ResourcesRow,embedded:bool)->(u32,u32,String,Vec<u32>){
    let kind=match plan.str(row.source){
        exact_plan_analysis::page::SOURCE=>1,
        crate::wall_time::SOURCE=>2,
        _=>0,
    };
    let shape=plan.type_(row.ty);
    let features=flags(&[!row.args.is_empty(),row.keep,row.reader,row.initial.len!=0,
        viewport_placeholder(row),!row.each.is_empty(),shape.kind!=TypeKind::Record,
        !row.gate.is_empty(),embedded,plan.facts.development]);
    let mut text=String::new();
    let mut meta=vec![shape.fields.len as u32,0,0,0,0];
    for id in shape.fields.iter() {
        let field=plan.field(id);
        let t=plan.type_(field.ty);
        let name=plan.str(field.name);
        let ty=match t.kind {
            TypeKind::Bool=>1, TypeKind::Number=>2, TypeKind::String=>3,
            TypeKind::Option if t.elem.is_some_and(|id|plan.type_(id).kind==TypeKind::Number)=>4,
            _=>0,
        };
        let tag=vp::FIELDS.iter().position(|&f|f==name).unwrap_or(if name=="platform"{10}else{11});
        meta.extend([tag as u32,ty,text.len() as u32,name.len() as u32]);
        text.push_str(name);
    }
    (kind,features,text,meta)
}

pub(crate) fn viewport_admit(plan:&Plan,embedded:bool)->Result<(),(exact_plan::StrId,String)>{
    for row in plan.resources.iter().filter(|r|platform(plan,r)) {
        let (kind,f,s,m)=descriptor(plan,row,embedded);
        if k::web_viewport_row_request(true,kind,f).unwrap()==1 {
            crate::wall_time::admit(plan,row).map_err(|e|(row.name,e))?;
            continue;
        }
        emit(15,f,kind,&s,"",&m, || match reference_viewport_admit(plan,embedded) {
            Err((id,e)) if row.name==id=>Err(e),_=>Ok(String::new())
        }).map_err(|e|(row.name,e))?;
    }
    Ok(())
}

pub(crate) fn platform_row(plan:&Plan,row:&exact_plan::ResourcesRow)->Checked<String>{
    let (kind,mut f,mut s,mut m)=descriptor(plan,row,false);
    let request=k::web_viewport_row_request(false,kind,f).unwrap();
    if request==1 {
        let offset=k::web_viewport_count(vp::mask(&Reads::of(plan))).unwrap();
        return crate::wall_time::row(plan,row,offset as usize)
    }
    let mut extra=String::new();
    if request==2 {
        let all=Reads::of(plan);
        let shared=shared_viewport(plan);
        let isolated=shared.then(||declaration_reads(plan,row));
        let local=isolated.as_ref().unwrap_or(&all);
        m[1]=vp::mask(&all);
        m[2]=vp::mask(local);
        let whole=vp::facts(local,false,&mut m,&mut s,&mut Vec::new());
        m[3]=whole;
        let code=crate::vp::plan_view::code(plan);
        let mut gates=vec![0;row.gate.len as usize];
        let count=k::web_viewport_gate_codes(row.gate.start,row.gate.len,&code.args,&mut gates).unwrap();
        assert_eq!(count,gates.len() as i64);
        let mut completed=0;
        let mut failure=None;
        loop {
            let request=k::web_viewport_gate(row.gate.len as u32,completed,failure.is_some()).unwrap();
            match request {
                0=>break,
                3=>return Err(failure.unwrap()),
                1|2=>{
                    let arg=gates[completed as usize];
                    match crate::resource::expr(plan,exact_plan::Code{offset:(arg>>32) as u32,len:arg as u32}){
                        Ok(g) if request==1=>extra=g,
                        Ok(_)=>{},
                        Err(e)=>failure=Some(e),
                    }
                    completed+=1;
                }
                _=>unreachable!(),
            }
        }
        m[4]=extra.len() as u32;
        let mut disabled=false;
        if let Some((baked,enabled))=plan.facts.viewport_bake.get(&row.name.0) {
            extra.push_str(&value(baked)?);
            disabled=!*enabled;
        }
        f|=flags(&[shared,!crate::wall_time::reads(plan).is_empty(),!shared&&gated_viewport(plan),disabled])<<10;
    }
    emit(16,f,kind,&s,&extra,&m, || reference_platform_row(plan,row))
}

pub(super) fn platform_wire(plan:&Plan,runtime:String)->Checked<String>{
    let enabled=platforms(plan);
    let reads=Reads::of(plan);
    let initializers=plan.slots.iter().map(|s|s.init).collect::<Vec<_>>();
    let init=vp::mask(&Reads::of_codes(plan,&initializers,&[]));
    let f=flags(&[plan.facts.development,enabled,gated_viewport(plan),shared_viewport(plan),keyed(plan),
        k::web_viewport_count(init).unwrap()!=0,crate::viewport_list::enabled(plan),
        plan.facts.covered_regions.get(),plan.router.is_some(),crate::control::admission::outside(plan),
        crate::routes::enabled(plan),plan.facts.cold_region.is_some()]);
    let mut extra=String::new();
    if !crate::wall_time::reads(plan).is_empty(){extra.push_str(&crate::wall_time::sample(plan))}
    let events=extra.len() as u32;
    if let Some(s)=crate::wall_time::events(plan){extra.push_str(&s)}
    let subscriber=extra.len() as u32;
    if let Some(s)=crate::viewport_pointer::subscriber(plan,&reads){extra.push_str(&s)}
    emit(17,f,vp::mask(&reads),&runtime,&extra,&[events,subscriber], || reference_platform_wire(plan,runtime.clone()))
}

fn platform_helpers(s:&str,dev:bool,projected:bool,gated:bool,scalar:bool)->Checked<String>{
    emit(18,flags(&[dev,projected,gated,scalar]),0,s,"",&[], || reference_platform_helpers(s,dev,projected,gated,scalar))
}
