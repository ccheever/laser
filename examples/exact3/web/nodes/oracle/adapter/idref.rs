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
