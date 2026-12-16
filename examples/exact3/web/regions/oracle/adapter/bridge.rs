// A final, non-power-of-two capacity stays inside the ABI on 64-bit
// hosts. A saturated writer must never retry the same capacity.
fn next_region_capacity(current:usize)->Option<usize>{
    let limit=(u32::MAX as usize).min(isize::MAX as usize);
    (current<limit).then(||current.saturating_mul(2).min(limit))
}

fn write_k(mut f: impl FnMut(&mut [u8])->Result<i64,regions_k::LaserError>) -> Result<String,String> {
    let mut dst=vec![0;512];
    loop {
        let len=f(&mut dst).map_err(|e| format!("{e:?}"))?;
        match len {
            -1=>{
                let next=next_region_capacity(dst.len()).ok_or("Region output exceeds ABI extent")?;
                dst.try_reserve_exact(next-dst.len()).map_err(|e|e.to_string())?;
                dst.resize(next,0);
            },
            n if n<0=>return Err(format!("K region error {n}")),
            n=>return Ok(String::from_utf8(dst[..n as usize].to_vec()).unwrap()),
        }
    }
}

fn wire(ops:&[exact_plan::bytecode::Instruction])->Vec<u32> {
    ops.iter().flat_map(|i|[i.op as u32,i.args[0] as u32,i.pc as u32]).collect()
}
fn router_id(plan:&Plan)->u32 {
    plan.router.map_or(u32::MAX,|r|r.0)
}
fn region_flags(plan:&Plan)->i32 {
    let slots=plan.slots.iter().map(|s| {
        let literal=exact_plan::bytecode::is_literal(plan,plan.code(s.init));
        (s.owner.is_some() as u8) | (s.persist as u8)<<1 | (literal as u8)<<2 | (plan.type_(s.ty).kind as u8)<<3
    }).collect::<Vec<_>>();
    let routes=plan.routes.iter().map(|r| r.render as u8 | (r.notfound as u8)<<7).collect::<Vec<_>>();
    regions_k::web_regions_read(router_id(plan),&slots,&routes,!plan.resources.is_empty(),!plan.mutations.is_empty(),
        crate::commands::browser(plan),crate::window_mode::enabled(plan),false,false,false,false).unwrap()
}

fn string_pairs<K:AsRef<str>,V:AsRef<str>>(pairs:impl IntoIterator<Item=(K,V)>)->(Vec<u8>,Vec<u32>) {
    let mut store=vec![];
    let mut rows=vec![];
    for (key,value) in pairs {
        for field in [key.as_ref(),value.as_ref()] {
            rows.extend([u32::try_from(store.len()).unwrap(),u32::try_from(field.len()).unwrap()]);
            store.extend_from_slice(field.as_bytes());
        }
    }
    (store,rows)
}


fn baked_columns(plan:&Plan)->Vec<u32>{
    plan_view::baked(plan.regions.len(),plan.baked_arms().iter().map(|(i,n)|(i.0 as usize,*n)))
}

fn region_links(plan:&Plan,view:&plan_view::View,guarded:bool)->(Vec<u32>,Vec<u32>){
    let mut nodes=vec![0;2*plan.nodes.len()];
    let mut arms=vec![0;3*view.arms.len()];
    let mut selected=vec![];
    let tags=if guarded {
        name_guards(plan).tags.as_slice()
    } else {
        selected=(0..plan.regions.len()).map(|id|plan.route_arm(id as u32)
            .map_or(plan_view::NONE,|n|n.try_into().unwrap())).collect();
        &[]
    };
    let n=regions_k::web_regions_ancestry(&view.nodes,&view.regions,&view.arms,&baked_columns(plan),
        &selected,tags,guarded,&mut nodes,&mut arms).unwrap();
    assert_eq!(n,(plan.nodes.len()+view.arms.len()) as i64);
    (nodes,arms)
}

fn region_ancestry(plan:&Plan,guarded:bool)->(Vec<u32>,Vec<u32>){
    region_links(plan,&plan_view::view(plan),guarded)
}

fn file_bytes(files:&Files,path:&str,content:&[u8],op:u32)->Option<Vec<u8>>{
    let flat=file_map::flat(files);
    let mut dst=vec![0;flat.len()+8+path.len()+content.len()];
    let n=regions_k::web_regions_files(&flat,path.as_bytes(),content,op,&mut dst).unwrap();
    if n== -4 {return None}
    dst.truncate(usize::try_from(n).expect("invalid publication data"));
    Some(dst)
}
fn file_edit(files:&mut Files,path:&str,content:&[u8],op:u32){
    *files=file_map::unflat(&file_bytes(files,path,content,op).expect("missing file"));
}

// Keep the K route owner's published image. Each lookup borrows a
// disposable copy with room for the request and temporary trie walk.
struct RegionPatterns {
    image: Vec<u32>,
    fallback: Option<u32>,
    tracked: bool,
}
impl RegionPatterns {
    fn new(plan:&Plan)->Self { Self::publish(plan,true) }
    fn literal(plan:&Plan)->Self { Self::publish(plan,false) }
    fn publish(plan:&Plan,tracked:bool)->Self {
        let mut store=vec![];
        let mut rows=vec![];
        for route in plan.routes.iter(){
            for s in [plan.str(route.name),plan.str(route.pattern)] {
                rows.extend([u32::try_from(store.len()).unwrap(),s.len().try_into().unwrap()]);
                store.extend_from_slice(s.as_bytes());
            }
            let domain=plan.route_static_pages(route);
            rows.extend([route.notfound as u32,domain.as_ref().map_or(u32::MAX,|v|v.len().try_into().unwrap())]);
            for s in domain.into_iter().flatten() {
                rows.extend([u32::try_from(store.len()).unwrap(),s.len().try_into().unwrap()]);
                store.extend_from_slice(s.as_bytes());
            }
        }
        #[cfg(test)] let scan=!tracked || plan.facts.scan_route_patterns;
        #[cfg(not(test))] let scan=!tracked;
        let (fallback,image)=Self::run(plan,&store,&rows,&[],scan,tracked);
        assert!(image.len()>=16 && image[6]!=0);
        Self{image,fallback,tracked}
    }
    fn run(_plan:&Plan,store:&[u8],rows:&[u32],image:&[u32],scan:bool,_tracked:bool)->(Option<u32>,Vec<u32>){
        let mut capacity=image.len()+2048;
        let mut request=vec![0;128+store.len()*6+rows.len()*24];
        let mut answer=[0;16];
        loop {
            let mut heap=vec![0;capacity];
            heap[..image.len()].copy_from_slice(image);
            let n=regions_k::web_regions_pattern(store,rows,image.is_empty(),scan,&mut request,&mut answer,&mut heap).unwrap();
            if n== -1 {
                capacity=next_region_capacity(capacity).expect("route table extent");
                continue
            }
            #[cfg(test)]
            if _tracked {
                // The Plan counter includes the shared index's construction
                // once. Translating a warm plan into a private ABI image is
                // adapter work. Record that cost separately from lookups.
                let visits=_plan.facts.route_index_work.get();
                if image.is_empty() && visits!=0 {
                    eprintln!("region route image conversion: {} visits",heap[7]);
                } else {
                    _plan.facts.route_index_work.set(visits+u64::from(heap[7]));
                }
            }
            heap.truncate(heap[4] as usize);
            return (u32::try_from(n).unwrap().checked_sub(1),heap)
        }
    }
    fn lookup(&self,plan:&Plan,url:&str)->Option<u32>{
        Self::run(plan,url.as_bytes(),&[],&self.image,false,self.tracked).0
    }
}

// Marshal plan variants without folding options, classifying floats,
// quoting strings, or choosing JSON record syntax.
fn region_settled(value:&exact_plan::Value)->Result<String,String>{
    use exact_plan::Value;
    let mut pending=vec![value];
    let mut store=vec![];
    let mut cells=vec![];
    while let Some(item)=pending.pop(){
        let cell=match item {
            Value::Unit=>[0,0,0],
            Value::Bool(v)=>[1+u32::from(*v),0,0],
            v @ exact_plan::str_value!()=>{
                let text=v.text();
                let start=store.len().try_into().unwrap();
                store.extend_from_slice(text.as_bytes());
                [3,start,text.len().try_into().unwrap()]
            }
            Value::Number(n)=>[4,n.to_bits() as u32,(n.to_bits()>>32) as u32],
            Value::Option(None)=>[5,0,0],
            Value::Option(Some(inner))=>{
                pending.push(inner);
                [6,0,0]
            }
            Value::List(values)|Value::Record(values)=>{
                pending.extend(values.iter().rev());
                [if matches!(item,Value::List(_)){7}else{8},values.len().try_into().unwrap(),0]
            }
        };
        cells.extend(cell);
    }
    let mut levels=vec![0;cells.len()/3];
    write_k(|dst|regions_k::web_regions_settled(&store,&cells,&mut levels,dst))
}

fn region_walk_words(plan:&Plan,roots:Vec<exact_plan::Code>,inputs:bool,mode:u32,wanted:u32)->Vec<u64>{
    let code=plan_view::code(plan);
    let roots=roots.into_iter().map(plan_view::pack).collect::<Vec<_>>();
    let mut ranges=vec![0;code.args.len()+code.pages.len()+16];
    let mut ends=vec![0;code.resources.len()/7];
    let mut stack=vec![0;roots.len()+16];
    let mut dst=vec![0;64];
    loop {
        let n=regions_k::web_regions_walk(&plan.code,&roots,&code.derives,&code.args,&code.pages,
            &code.init,&code.resources,code.router,mode,wanted,inputs,&mut ranges,&mut ends,
            &mut stack,&mut dst).unwrap();
        if n== -1 {
            for v in [&mut stack,&mut ranges,&mut dst] {
                v.resize(next_region_capacity(v.len()).expect("region walk extent"),0);
            }
            continue
        }
        dst.truncate(n.try_into().expect("invalid region bytecode"));
        return dst
    }
}
fn region_instructions(words:Vec<u64>)->Vec<exact_plan::bytecode::Instruction>{
    assert_eq!(words.len()%6,0);
    words.chunks_exact(6).map(|r|exact_plan::bytecode::Instruction{
        pc:r[0] as usize,op:exact_plan::Opcode::ALL[r[1] as usize],
        args:[r[2],r[3],r[4]],number:f64::from_bits(r[5]),
    }).collect()
}
fn region_walk(plan:&Plan,roots:Vec<exact_plan::Code>)->Vec<exact_plan::bytecode::Instruction>{
    region_instructions(region_walk_words(plan,roots,false,0,0))
}
fn region_access(plan:&Plan,root:exact_plan::Code,wanted:exact_plan::Opcode)->BTreeSet<u32>{
    region_walk_words(plan,vec![root],false,1,wanted as u32).into_iter().map(|v|v as u32).collect()
}
