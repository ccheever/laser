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

fn validators(headers:&[(String,String)])->(Option<String>,Option<String>){
    let mut offsets=[0;2];
    let mut fields=[None,None];
    for (name,value) in headers {
        let old=offsets;
        assert!(ce_bindings::cd_extract_validators(name.as_bytes(),value.as_bytes(),&mut offsets,0).unwrap());
        for i in 0..2 {
            if old[i]!=offsets[i] {
                let v=offsets[i];
                fields[i]=Some(value[(v>>32) as usize..(v as u32) as usize].to_owned());
            }
        }
    }
    let [etag,modified]=fields;
    (etag,modified)
}
