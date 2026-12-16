    fn steps(&self)->Vec<u8>{
        self.fields.iter().map(|f|f.blend as u8).collect()
    }
    pub fn pack<const SLOTS:usize>(&self,before:&[[f32;4]],now:&[[f32;4]])->Vec<u8>{
        let words=|v:&[[f32;4]]|v.as_flattened().iter().map(|x|x.to_bits()).collect::<Vec<_>>();
        let mut dst=vec![0;usize::try_from(u32::try_from(SLOTS).unwrap().checked_mul(32).and_then(|n| n.checked_add(4)).unwrap()).unwrap()];
        match k::rc_snippet_pack(SLOTS.try_into().unwrap(),&self.steps(),&words(before),&words(now),&mut dst).unwrap(){
            0=>dst,
            1=>panic!("pack every declared field"),
            2=>panic!("increase the snippet's packed slots"),
            3=>panic!("attempt to shift left with overflow"),
            4=>panic!("snippet exceeds the portable storage limit"),
            _=>unreachable!()
        }
    }
    pub fn blend<const SLOTS:usize>(&self,bytes:&[u8],phase:f32)->Vec<SnippetValue>{
        let mut values=vec![0;usize::try_from(u32::try_from(self.fields.len()).unwrap().checked_mul(4).unwrap()).unwrap()];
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
        let mut shadow=[0];
        let mut call=|dst:&mut [u8]|k::rc_scope(self.source.as_bytes(),ns.as_bytes(),unscoped,&mut shadow,dst).unwrap();
        let n=call(&mut []);
        assert_ne!(n,u64::MAX,"invalid or oversized shader source");
        if n==u64::MAX-1{panic!("effect `{}` has no `fn effect`",self.name)}
        if n>>63!=0{
            let pair=shadow[0];
            crate::refusal::post_shadowed(self.name,&self.source[usize::try_from(pair >> 32).unwrap()..u32::try_from(pair & u64::from(u32::MAX)).unwrap() as usize])
        }
        let mut dst=vec![0;usize::try_from(u32::try_from(n).unwrap()).unwrap()];
        assert_eq!(call(&mut dst),n);
        String::from_utf8(dst).unwrap()
    }
}
#[cfg(not(exact_baked_shaders))]
pub(crate) fn tokens(source:&str)->impl Iterator<Item=(usize,usize)>+'_{
    let mut pos=0;
    std::iter::from_fn(move||{
        let pair=k::rc_next_token(source.as_bytes(),pos).unwrap();
        pos=u32::try_from(pair & u64::from(u32::MAX)).unwrap();
        (pair!=0).then_some((usize::try_from(pair >> 32).unwrap(),pos as usize))
    })
}
