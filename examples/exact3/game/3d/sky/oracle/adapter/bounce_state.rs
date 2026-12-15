impl Bouncing for State {
    fn register(&mut self,r:&mut Registrar<'_>,light:&mut Option<PayloadId>,initial:&[u8;128]){
        let request=k::g3_bounce_register(light.is_some(),0).unwrap();
        if request.first!=0 {*light=Some(r.payload_record(initial))}
        r.look::<DiffuseBounce>();
        let slot=r.payload_record(&[0;128]);
        let q=k::g3_bounce_register(true,slot.index()).unwrap();
        r.shader_part(q.op,&[q.generation,q.target]);
        self.slot=Some(slot);
    }
    #[cfg(not(exact_baked_shaders))]
    fn text(&self,text:&mut String){
        expand(text,self.slot.expect("bounce registered").index(),crate::text::shader!("bounce.wgsl"));
    }
    fn sync(&mut self,changes:&Changes<'_>,out:&mut Records<'_>){
        let mut update=None;
        for (owner,value) in changes.of::<DiffuseBounce>(){
            match k::g3_bounce_sync(out.view().is_some(),value.is_some(),self.owner.as_ref()==Some(owner)).unwrap(){
                0=>{},
                1=>{update=Some(value.unwrap().encode());self.owner=Some(owner.clone());},
                2=>{self.owner=None;update=Some([0;128]);},
                _=>unreachable!()
            }
        }
        if let Some(bytes)=update {out.update_payload(self.slot.expect("bounce registered"),&bytes);}
    }
}

#[cfg(not(exact_baked_shaders))]
fn expand(text:&mut String,slot:u32,shader:&str){
    let mut dst=vec![0;(text.len()+shader.len())*6+128];
    let mut work=vec![0;text.len()+shader.len()];
    let n=k::g3_bounce_text(text.as_bytes(),shader.as_bytes(),slot,&mut dst,&mut work).unwrap();
    assert_ne!(n,u32::MAX,"ambient light sum");
    dst.truncate(n as usize);
    *text=String::from_utf8(dst).unwrap();
}
#[cfg(all(test,not(exact_baked_shaders)))]
fn add_bounce(text:&mut String,slot:u32){expand(text,slot,"")}
