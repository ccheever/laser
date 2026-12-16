pub(super) fn scan(p: &Plan) -> (Vec<u32>, usize) {
    let (view,data)=plan(p);
    let mut result=vec![0;p.nodes.len()+1];
    let count=abi::cp_tab_panels(&view,&data,&mut result).unwrap() as usize;
    (result[1..count+1].to_vec(),result[0] as usize)
}
