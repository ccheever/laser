    fn steps(&self)->Vec<u8>{
        self.fields.iter().map(|f|f.blend as u8).collect()
    }
    pub fn pack<const SLOTS:usize>(&self,before:&[[f32;4]],now:&[[f32;4]])->Vec<u8>{
        let words=|v:&[[f32;4]]|v.as_flattened().iter().map(|x|x.to_bits()).collect::<Vec<_>>();
        let mut dst=vec![0;SLOTS*32+4];
        match k::rc_snippet_pack(SLOTS.try_into().unwrap(),&self.steps(),&words(before),&words(now),&mut dst).unwrap(){
            0=>dst,
            1=>panic!("pack every declared field"),
            2=>panic!("increase the snippet's packed slots"),
            3=>panic!("attempt to shift left with overflow"),
            _=>unreachable!()
        }
    }
    pub fn blend<const SLOTS:usize>(&self,bytes:&[u8],phase:f32)->Vec<SnippetValue>{
        let mut values=vec![0;4*self.fields.len()];
        assert!(k::rc_snippet_blend(SLOTS.try_into().unwrap(),phase.to_bits(),&self.steps(),bytes,&mut values).unwrap());
        self.fields.iter().zip(values.chunks_exact(4)).map(|(f,v)|SnippetValue{
            name:f.name,stepped:f.blend==FieldBlend::Step,value:std::array::from_fn(|i|f32::from_bits(v[i]))
        }).collect()
    }
    #[cfg(not(exact_baked_shaders))]
    pub fn assemble<N:AsRef<str>>(&self,namespace:N)->String{self.namespaced(namespace.as_ref(),false)}
    #[cfg(all(debug_assertions,not(exact_baked_shaders)))]
    pub fn assemble_seeded<N:AsRef<str>>(&self,namespace:N)->String{self.namespaced(namespace.as_ref(),true)}
    #[cfg(not(exact_baked_shaders))]
    fn namespaced(&self,ns:&str,unscoped:bool)->String{
        let t:Vec<_>=tokens(self.source).map(|(a,b)|((a as u64)<<32)|b as u64).collect();
        let mut flags=vec![0;t.len()];
        let mut call=|dst:&mut [u8]|k::rc_scope(self.source.as_bytes(),ns.as_bytes(),&t,unscoped,&mut flags,dst).unwrap();
        let n=call(&mut []);
        if n==u64::MAX-1{panic!("effect `{}` has no `fn effect`",self.name)}
        if n>>63!=0{
            let pair=t[n as u32 as usize];
            crate::refusal::post_shadowed(self.name,&self.source[(pair>>32) as usize..pair as u32 as usize])
        }
        let mut dst=vec![0;n as usize];
        assert_eq!(call(&mut dst),n);
        String::from_utf8(dst).unwrap()
    }
}
#[cfg(not(exact_baked_shaders))]
pub(crate) fn tokens(source:&str)->impl Iterator<Item=(usize,usize)>+'_{
    let mut pos=0;
    std::iter::from_fn(move||{
        let pair=k::rc_next_token(source.as_bytes(),pos).unwrap();
        pos=pair as u32;
        (pair!=0).then_some(((pair>>32) as usize,pos as usize))
    })
}
