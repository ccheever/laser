pub(crate) mod tables {
    extern crate alloc;
    include!("tables.rs");
}

fn query(plan:&exact_plan::Plan, columns:&tables::Tables, op:u32, arg:u32)->(bool,Vec<u64>){
    let mut scratch=vec![0u32;columns.p.len()+plan.code.len()];
    loop {
        let mut result=vec![0;scratch.len()*2+8];
        let status=k::cp_bytecode(&columns.p,&columns.text,&plan.code,op,0,arg,&mut scratch,&mut result).unwrap();
        if status==3 {
            scratch.resize(scratch.len()*2,0);
            continue
        }
        assert!(status<=1,"invalid plan projection");
        note("cp_bytecode");
        result.truncate(1+result[0] as usize);
        result.remove(0);
        return (status==0,result)
    }
}

pub(crate) fn app_sources(plan:&exact_plan::Plan)->Vec<String>{
    query(plan,&tables::Tables::new(plan),26,0).1.into_iter()
        .map(|i|plan.str(exact_plan::StrId(i as u32)).to_owned()).collect()
}
pub(crate) fn has_app_sources(plan:&exact_plan::Plan)->bool{
    query(plan,&tables::Tables::new(plan),26,1).0
}
pub(crate) fn worker_font_weights(plan:&exact_plan::Plan)->Vec<u32>{
    let mut choices=Vec::new();
    let mut columns=tables::Tables::new(plan);
    let mut dynamic=false;
    for b in plan.bindings.iter().filter(|b|b.kind==exact_plan::BindingKind::Style
        && b.id==exact_schema::StyleId::FontWeight as u16) {
        columns.binding(&b);
        let (ok,values)=query(plan,&columns,13,0);
        if !ok {dynamic=true;break}
        choices.extend(values);
    }
    let mut result=vec![0;9];
    let n=k::mac_font_weights(dynamic,&choices,&mut result).unwrap();
    assert!(n<=9);
    note("mac_font_weights");
    result.truncate(n as usize);
    result
}

pub(crate) fn macos_target_triple()->&'static str{
    static TRIPLE:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    TRIPLE.get_or_init(||render(|dst|k::mac_target(cfg!(target_arch="x86_64"),false,&[],dst))).as_str()
}
pub(crate) fn swift_target_triple(minimum:&str)->String{
    render(|dst|k::mac_target(cfg!(target_arch="x86_64"),true,minimum.as_bytes(),dst))
}

pub(crate) mod core_plan {
    pub(crate) use super::has_app_sources;
    pub(crate) fn clipboard_writer_required(plan:&exact_plan::Plan)->bool {
        super::query(plan,&super::tables::Tables::new(plan),3,0).0
    }
}
