mod reply_order {
    use exact_core_plan::{PAGINATED, WorkTarget};
    use exact_plan::{Plan, StrId};
    include!("answer_pages.rs");
    include!("reply_order.rs");

    pub fn cases() {
        let p = contract::compile(include_str!("page.contract")).unwrap();
        let data = page_bytes(&p);
        assert_eq!(p.resource_pages.len(),1);
        let id = p.resource_pages[0].resource.0;
        for (code, name) in [(0,"reply_plain"),(PAGINATED,"reply_pages")] {
            for n in 0..256 {
                let mut requests = Vec::new();
                let mut targets = Vec::new();
                for i in 0..4 {
                    let target = match (n>>(i*2))&3 {
                        0 => WorkTarget::Mutation{index:0,source:StrId(0),fetch:None},
                        1 => WorkTarget::Resource(id as usize),
                        2 => WorkTarget::Member {family:0,id:i},
                        _ => WorkTarget::Resource(id as usize+1),
                    };
                    targets.push(match target {
                        WorkTarget::Resource(x)=>(1<<32)|x as u64,
                        WorkTarget::Member {family,..}=>(2<<32)|family as u64,
                        _=>0,
                    });
                    requests.push((target,0u64,i));
                }
                for live in [false,true] {
                    let result = reference(&p,code,&requests,live);
                    let mut expected = vec![result.len() as u64];
                    expected.extend(result);
                    super::record_bytes(name,99,&data,&targets,&[code.into(),live as u64],0,&expected);
                }
            }
        }
    }
}
