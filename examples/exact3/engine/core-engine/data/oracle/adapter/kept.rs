use ce_bindings::{CeConditional, CeConditionalMap};

pub(super) struct Conditional(CeConditionalMap, Vec<CeConditional>);
impl Default for Conditional {
    fn default() -> Self {
        Self(ce_bindings::ce_data_conditional_new().unwrap(), Vec::new())
    }
}
impl Conditional {
    fn remove(&mut self, ticket: &Ticket) -> Option<(usize, [u8;32])> {
        let mut row=CeConditional::default();
        match ce_bindings::ce_cancelled_work(&mut self.0,&mut self.1,*ticket,&mut row).unwrap() {
            0=>None,
            1=>{
                let words=[row.a,row.b,row.c,row.d];
                let key=core::array::from_fn(|i|words[i/8].to_le_bytes()[i%8]);
                Some((row.resource.try_into().unwrap(),key))
            }
            _=>panic!("invalid conditional loan")
        }
    }
    fn insert(&mut self, ticket: Ticket, (resource,key): (usize,[u8;32])) -> bool {
        let [a,b,c,d]=core::array::from_fn(|i|u64::from_le_bytes(key[8*i..8*i+8].try_into().unwrap()));
        let item=CeConditional{ticket,resource:resource as u64,a,b,c,d};
        loop {
            match ce_bindings::ce_data_keep_bind(&mut self.0,&mut self.1,&item).unwrap(){
                1=>return true,
                2 if self.1.try_reserve(1).is_ok()=>self.1.push(CeConditional::default()),
                _=>return false,
            }
        }
    }
}

fn declared(plan:&exact_plan::Plan,i:usize)->bool{
    plan.resources.get(i).is_some_and(|row|ce_bindings::cd_kept_declared(
        row.keep,row.transient,plan.fetch_named(plan.str(row.source)).is_some(),row.each.len
    ).unwrap())
}

fn header_fields(headers:&[(String,String)])->(bool,bool,Option<String>,Option<String>){
    let mut raw=Vec::new();
    let mut ends=Vec::with_capacity(headers.len()*2);
    for (name,value) in headers {
        for s in [name,value] {
            raw.extend_from_slice(s.as_bytes());
            ends.push(raw.len().try_into().unwrap());
        }
    }
    let mut spans=[0;2];
    let flags=ce_bindings::ce_data_headers(&raw,&ends,&mut spans).unwrap();
    assert_ne!(flags,u32::MAX);
    let read=|span:u64| (span!=0).then(||{
        let text=&raw[(span>>32) as usize..(span as u32) as usize];
        String::from_utf8(text.to_vec()).unwrap()
    });
    (flags&1!=0,flags&2!=0,read(spans[0]),read(spans[1]))
}
