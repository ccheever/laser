    fn try_reuse_fallback(&mut self,req:&ShapeRequest<'_>,rtl:bool)->Option<ShapedRun>{
        let text=&req.paragraph[req.target.clone()];
        for sub in [false,true]{
            for win in self.fallback_windows.iter_mut().rev(){
                let mut rows=vec![];
                let mut clusters=vec![];
                for run in &win.runs{
                    let begin=clusters.len() as u32;
                    if sub{
                        clusters.extend(run.glyphs.as_deref().unwrap_or_default().iter().map(|g|g.cluster));
                    }
                    rows.extend([run.bytes.start as u32,run.bytes.end as u32,run.font.0,
                        run.rtl as u32,run.glyphs.is_some() as u32,run.single_clean as u32,
                        run.sub_cursor as u32,begin,clusters.len() as u32,run.font.size().to_bits()]);
                }
                let mut range=[0;6];
                if !k::ct_window(win.text.as_bytes(),text.as_bytes(),&rows,&clusters,
                    win.cursor as u32,req.font.0,req.font.size().to_bits(),rtl,sub,win.lang==req.lang&&win.features==req.features,&mut range).unwrap(){continue;}
                let [row,next,offset,end,lo,hi]=range;
                let run=&mut win.runs[row as usize];
                let glyphs=if sub{
                    let glyphs=run.glyphs.as_deref()?;
                    let g:Vec<_>=glyphs.iter().flat_map(|g|[g.cluster,g.id,g.x_offset.to_bits()]).collect();
                    run.sub_cursor=end as usize;
                    let (cert,font)=self.fonts.face_cert(req.font);
                    loop{
                        let state=match &cert.safety{FaceSafety::Unsafe=>&[][..],FaceSafety::OpenType{state,..}=>state.as_slice()};
                        match k::ct_subslice(win.text[run.bytes.clone()].as_bytes(),&g,&range,state,&cert.left_overhang).unwrap(){
                            0=>return None,1=>break,n=>cert.ensure_left_overhangs(font,&[(n-2) as u16])
                        }
                    }
                    word_cache::rebased(&glyphs[lo as usize..hi as usize],offset,true)
                }else{
                    win.cursor=next as usize;
                    run.glyphs.take()?
                };
                let glyphs=word_cache::rebased(&glyphs,req.target.start as u32,false);
                let bits=if run.single_clean&&glyphs.len()>1{
                    self.certify_ltr_boundaries(req.font,req.paragraph,&req.target,&glyphs)
                }else{None};
                return Some(ShapedRun{glyphs:glyphs.into(),font:req.font,unsafe_to_break:bits.clone(),unsafe_to_concat:bits});
            }
        }
        None
    }
}
