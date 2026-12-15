fn dt_label(tag:&str,program:bool,index:usize)->String {
    let n=dt_ffi::dt_batch_label(tag.as_bytes(),program,index as u64,&mut []).unwrap();
    let mut dst=vec![0;n as usize];
    dt_ffi::dt_batch_label(tag.as_bytes(),program,index as u64,&mut dst).unwrap();
    String::from_utf8(dst).unwrap()
}

pub fn compile(case:&Case)->Result<exact_plan::Plan,String> {
    match dt_ffi::dt_prepare(0,case.path.is_some(),false).unwrap() {
        1=>contract::compile(&case.source),
        2=>contract::compile_path_source(case.path.as_ref().unwrap(),&case.source),
        _=>unreachable!(),
    }.map_err(|e|e.to_string())
}

pub fn prepare(case:&Case,index:usize)->Result<Prepared,Verdict>{
    let plan=compile(case);
    let path=case.path.is_some();
    let name=dt_label("",true,index);
    let program=match dt_ffi::dt_prepare(1,path,plan.is_ok()).unwrap() {
        3=>contract::lean::lean(&case.source,&name),
        4=>contract::lean::lean_path(case.path.as_ref().unwrap(),&name),
        6=>return Err(Verdict::Refused(plan.err().unwrap())),
        _=>unreachable!()
    };
    match dt_ffi::dt_prepare(3,path,program.is_ok()).unwrap() {
        5=>{},
        7=>return Err(Verdict::Emit(program.err().unwrap().to_string())),
        _=>unreachable!()
    }
    let plan=plan.unwrap();
    let has_component_defs=!plan.component_defs.is_empty();
    let oracle=oracle::Oracle::for_case(&plan,case);
    let (rust,data)=observe::run(plan,oracle,&case.events);
    Ok(Prepared{rust,has_component_defs,lean:leanrun::LeanCase{
        name,program:program.ok().unwrap(),oracle:data.map_or_else(String::new,|o|o.text()),
        events:case.events.iter().map(script::Event::lean).collect(),
    }})
}

fn dt_publish(case:&Case,p:Prepared,lean:Vec<String>)->Outcome{
    let observations=Some((p.rust.clone(),lean.clone()));
    let mut property=Ok(());
    let mut cmp=lean.clone();
    let mut observed=Some(p.rust);
    let mut result=None;
    let mut op=0;
    let verdict=loop {
        op=dt_ffi::dt_batch_result(op,property.is_ok(),p.has_component_defs,
                                   matches!(result,Some(Verdict::Agree))).unwrap();
        match op {
            1=>property=property_corpus::check(case,observed.as_ref().unwrap(),false),
            2=>property=property_corpus::check(case,&lean,false),
            3=>cmp=strip_lifted_component_lines(cmp),
            4=>result=Some(compare(observed.take().unwrap(),std::mem::take(&mut cmp))),
            5=>break Verdict::Expectation(property.unwrap_err()),
            6=>break result.unwrap(),
            _=>unreachable!()
        }
    };
    Outcome{case:case.clone(),observations,verdict}
}

fn dt_batch_bounds(plan:&[u64],n:usize,index:usize)->std::ops::Range<usize>{
    let mut bounds=[0;2];
    assert!(dt_ffi::dt_batch_range(plan,n as u64,index as u64,&mut bounds).unwrap());
    bounds[0] as usize..bounds[1] as usize
}

fn dt_workers<T:Send>(plan:&[u64],execute:impl Fn(usize)->T+Sync,why:&str)->Vec<T>{
    use std::sync::Mutex;
    let slots=(0..plan[1]).map(|_|Mutex::new(None)).collect::<Vec<_>>();
    let next=Mutex::new(0);
    std::thread::scope(|scope|{
        for _ in 0..plan[2] {
            scope.spawn(|| loop {
                let ticket=dt_ffi::dt_batch_claim(plan,&mut *next.lock().unwrap()).unwrap();
                if ticket==u64::MAX {break}
                let value=execute(ticket as usize);
                *slots[ticket as usize].lock().expect("batch slot")=Some(value);
            });
        }
    });
    slots.into_iter().map(|slot|slot.into_inner().expect("batch slot").expect(why)).collect()
}

pub fn check(cases:Vec<Case>,batch:usize,tag:&str)->Result<Vec<Outcome>,String>{
    let env=std::env::var("DIFFTEST_JOBS").unwrap_or_default();
    let cores=std::thread::available_parallelism().map_or(0,|n|n.get());
    let mut plan=[0;3];
    dt_ffi::dt_batch_plan(cases.len() as u64,batch as u64,cores as u64,env.as_bytes(),&mut plan).unwrap();
    struct Batch {
        slots:Vec<u32>,
        ready:Vec<Option<Prepared>>,
        errors:Vec<Option<Verdict>>,
    }
    let batches=dt_workers(&plan,|b|{
        let chunk=&cases[dt_batch_bounds(&plan,cases.len(),b)];
        let entries=chunk.iter().enumerate().map(|(i,c)|prepare(c,i)).collect::<Vec<_>>();
        let success=entries.iter().map(|r|u8::from(r.is_ok())).collect::<Vec<_>>();
        let mut slots=vec![0;chunk.len()];
        let n=dt_ffi::dt_batch_slots(&success,&mut slots).unwrap();
        let mut ready=(0..n).map(|_|None).collect::<Vec<_>>();
        let mut errors=(0..chunk.len()).map(|_|None).collect::<Vec<_>>();
        for (i,entry) in entries.into_iter().enumerate(){
            match entry {
                Ok(p)=>ready[slots[i] as usize]=Some(p),
                Err(v)=>errors[i]=Some(v),
            }
        }
        Batch{slots,ready,errors}
    },"every batch prepared");
    let results=dt_workers(&plan,|b|{
        let lean=batches[b].ready.iter().map(|p|clone_case(&p.as_ref().unwrap().lean)).collect::<Vec<_>>();
        leanrun::run(&lean,&work_dir(),&dt_label(tag,false,b))
    },"every batch ran");
    let mut out=Vec::with_capacity(cases.len());
    for (b,(mut chunk,result)) in batches.into_iter().zip(results).enumerate(){
        let mut lean=result?.into_iter().map(Some).collect::<Vec<_>>();
        for (i,c) in cases[dt_batch_bounds(&plan,cases.len(),b)].iter().enumerate() {
            let slot=chunk.slots[i];
            out.push(if slot==u32::MAX {
                Outcome{case:c.clone(),verdict:chunk.errors[i].take().unwrap(),observations:None}
            } else {
                let lines=lean.get_mut(slot as usize).and_then(Option::take).expect("one result per prepared case");
                dt_publish(c,chunk.ready[slot as usize].take().unwrap(),lines)
            });
        }
    }
    Ok(out)
}
