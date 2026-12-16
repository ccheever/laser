pub(crate) fn instance_id(plan:&Plan,site:usize,name:&str)->String {
    let depth=arms(plan,site).iter().filter(|arm|
        plan.region(plan.arm(**arm).region).kind==RegionKind::Each).count();
    let mut raw=vec![0;name.len()+32];
    let mut quoted=vec![0;6*raw.len()+2];
    crate::nodes_adapter::bytes(6*quoted.len()+80,|b|
        crate::webnodes_k::ffi::web_nodes_instance(name.as_bytes(),site.try_into().unwrap(),
            depth.try_into().unwrap(),&mut raw,&mut quoted,b))
}

impl IdText {
    pub(crate) fn concat(left:Option<Self>,right:Option<Self>)->Self{
        fn view(v:Option<&IdText>)->(u32,&str,&str){
            match v {
                Some(IdText::Constant(s))=>(0,s,s),
                Some(IdText::Edges{prefix,suffix})=>(1,prefix,suffix),
                None=>(2,"","")
            }
        }
        let (a,p,_)=view(left.as_ref());
        let (b,_,s)=view(right.as_ref());
        let mut detail=[0;2];
        let mut text=crate::nodes_adapter::bytes(p.len()+s.len(),|out|
            crate::webnodes_k::ffi::web_nodes_concat(a,b,p.as_bytes(),s.as_bytes(),&mut detail,out));
        match detail[0] {
            0=>Self::Constant(text),
            1=>Self::Edges{suffix:text.split_off(detail[1] as usize),prefix:text},
            _=>unreachable!(),
        }
    }
}

pub(crate) fn arms(plan:&Plan,site:usize)->Vec<exact_plan::ArmsId> {
    let v=crate::plan_view::view(plan);
    let mut out=vec![0;v.arms.len()];
    let n=crate::webnodes_k::ffi::web_nodes_arms(site.try_into().unwrap(),
        &v.nodes,&v.regions,&v.arms,&mut out).unwrap();
    out.truncate(n.try_into().unwrap());
    out.into_iter().map(exact_plan::ArmsId).collect()
}

#[derive(PartialEq)]
pub(crate) struct ComponentCopy(u32);

fn component_copies<'a>(plan:&'a Plan<'_>)->Result<&'a std::rc::Rc<[ComponentCopy]>,String> {
    if let Some(copies)=plan.facts.dialog_copies.get(){return Ok(copies)}
    let source=plan.idref_sources.ok_or("showModal needs mapped component copies")?.json(&plan.encode());
    let mut tape=vec![0;source.len()];
    let mut ids=vec![0;source.len()];
    let count=crate::webnodes_k::ffi::web_nodes_copies(source.as_bytes(),&mut tape,&mut ids).unwrap();
    let n=usize::try_from(count).map_err(|_|"showModal needs mapped component copies")?;
    ids.truncate(n);
    Ok(plan.facts.dialog_copies.get_or_init(||ids.into_iter().map(ComponentCopy).collect::<Vec<_>>().into()))
}

fn parent(plan:&Plan,site:usize)->Option<usize>{
    let v=crate::plan_view::view(plan);
    let index=crate::webnodes_k::ffi::web_nodes_parent(
        &v.nodes,&v.regions,&v.arms,site.try_into().unwrap()).unwrap();
    (index!=crate::plan_view::NONE).then_some(index as usize)
}

fn id_binding(plan:&Plan,site:usize)->Option<exact_plan::BindingsRow>{
    binding(plan,site,PropId::Id)
}

pub(crate) fn site_scope(plan:&Plan,parent:Option<NodesId>,arm:Option<exact_plan::ArmsId>)->Scope {
    let v=crate::plan_view::view(plan);
    let index=crate::webnodes_k::ffi::web_nodes_scope(parent.map_or(u32::MAX,|p|p.0),
        arm.map_or(u32::MAX,|a|a.0),&v.nodes,v.arms.len().try_into().unwrap()).unwrap();
    u32::try_from(index).unwrap().checked_sub(1)
        .map(|a|Scope::at_arm(plan,exact_plan::ArmsId(a))).unwrap_or_default()
}
