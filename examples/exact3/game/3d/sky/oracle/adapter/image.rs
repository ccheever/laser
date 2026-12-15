impl Ibl{
    pub(crate) fn new(map:EnvironmentMap)->Self{
        map.validate().expect("valid EnvironmentMap");
        Self{map:Some(map),payload:None}
    }
    pub(crate) fn register(&mut self,r:&mut Registrar<'_>,light:&mut Option<PayloadId>,initial:&[u8;128]){
        let q=k::g3_ibl_register(self.map.is_some(),light.is_some(),0).unwrap();
        assert_ne!(q.op,0,"ibl registered once");
        let map=self.map.take().unwrap();
        if q.first!=0 {*light=Some(r.payload_record(initial))}
        let (m,sh)=map.fields();
        let mut bytes=[0;128];
        assert!(k::g3_ibl_encode(&m,&sh,&mut bytes).unwrap());
        let id=r.payload_record(&bytes);
        let q=k::g3_ibl_register(true,true,id.index()).unwrap();
        r.texture(q.serial as u32,[m.width,m.height],map.rgba);
        r.shader_part(q.op,&[q.generation,q.target]);
        self.payload=Some(id);
    }
    #[cfg(not(exact_baked_shaders))]
    pub(crate) fn text(&self,text:&mut String){
        let index=self.payload.expect("ibl registered").index();
        let mut dst=vec![0;3*(text.len()+WGSL.len())+128];
        let mut work=vec![0;dst.len()];
        let size=k::g3_ibl_text(text.as_bytes(),WGSL.as_bytes(),index,&mut dst,&mut work).unwrap();
        assert_ne!(size,u32::MAX);
        dst.truncate(size as usize);
        *text=String::from_utf8(dst).unwrap();
    }
}
