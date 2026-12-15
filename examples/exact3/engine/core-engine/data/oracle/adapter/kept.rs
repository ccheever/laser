#[derive(Default)]
pub(super) struct Conditional(Vec<u64>);

fn words(key:[u8;32])->[u64;4]{
    core::array::from_fn(|i|u64::from_le_bytes(key[8*i..8*i+8].try_into().unwrap()))
}
impl Conditional{
    fn remove(&mut self,ticket:&Ticket)->Option<(usize,[u8;32])>{
        let mut removed=[0;5];
        let count=(self.0.len()/6).try_into().unwrap();
        match ce_bindings::ce_cancelled_work(&mut self.0,count,*ticket,&mut removed).unwrap(){
            0=>None,
            1=>{
                self.0.truncate(self.0.len()-6);
                let key=core::array::from_fn(|i|removed[1+i/8].to_le_bytes()[i%8]);
                Some((removed[0].try_into().unwrap(),key))
            }
            _=>panic!("invalid conditional table")
        }
    }
    fn insert(&mut self,ticket:Ticket,entry:(usize,[u8;32])){
        let count=(self.0.len()/6).try_into().unwrap();
        let key=words(entry.1);
        loop {
            let r=ce_bindings::ce_data_keep_bind(&mut self.0,count,ticket,entry.0 as u64,&key).unwrap();
            assert_ne!(r,u64::MAX);
            if r>>32==0 {
                self.0.truncate(r as usize*6);
                return
            }
            self.0.resize((r>>32) as usize*6,0);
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
