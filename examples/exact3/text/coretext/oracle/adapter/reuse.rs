    fn try_reuse_fallback(&mut self,req:&ShapeRequest<'_>,rtl:bool)->Option<ShapedRun>{
        let text=&req.paragraph[req.target.clone()];
        let session=self.fallback_windows.0.get_mut();
        let mut info=[0;10];
        if !session.ct_select_run(0,text.as_bytes(),req.lang.0,req.features.0,req.font.0,
            req.font.size().to_bits(),rtl as u32,&mut info).unwrap(){return None;}
        let [_,_,_,_,lo,hi,bytes,count,clean,sub]=info;
        let mut raw=vec![0;5*(hi-lo) as usize];
        let mut bytes=vec![0;(bytes*sub) as usize];
        let mut triples=vec![0;3*(count*sub) as usize];
        assert!(session.ct_fetch_run(0,&info,req.target.start as u32,&mut bytes,&mut triples,&mut raw).unwrap());
        if sub!=0 {
            let (cert,font)=self.fonts.face_cert(req.font);
            loop{
                let state=match &cert.safety{FaceSafety::Unsafe=>&[][..],FaceSafety::OpenType{state,..}=>state.as_slice()};
                match k::ct_subslice(&bytes,&triples,&info,state,&cert.left_overhang).unwrap(){
                    0=>return None,1=>break,n=>cert.ensure_left_overhangs(font,&[(n-2) as u16])
                }
            }
        }
        let glyphs=decode_run(&raw);
        let bits=if clean!=0&&glyphs.len()>1{
            self.certify_ltr_boundaries(req.font,req.paragraph,&req.target,&glyphs)
        }else{None};
        Some(ShapedRun{glyphs,font:req.font,unsafe_to_break:bits.clone(),unsafe_to_concat:bits})
    }
}
