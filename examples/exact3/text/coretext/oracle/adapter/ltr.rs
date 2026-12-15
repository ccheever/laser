        let (cert,font)=self.fonts.face_cert(font_id);
        let g:Vec<_>=glyphs.iter().flat_map(|g|[g.cluster,g.id,g.advance.to_bits()]).collect();
        let mut bits=vec![0;glyphs.len()];
        let mut missing=vec![0;glyphs.len()];
        loop{
            let state=match &cert.safety{FaceSafety::Unsafe=>&[][..],FaceSafety::OpenType{state,..}=>state.as_slice()};
            let n=k::ct_ltr(paragraph.as_bytes(),target.start as u32,target.end as u32,&g,state,&cert.left_overhang,&mut bits,&mut missing).unwrap();
            if n==0{return None;}
            if n>>32==0{return Some(bits[..n as usize].iter().map(|&x|x!=0).collect());}
            let ids:Vec<_>=missing[..(n>>32) as usize].iter().map(|&x|x as u16).collect();
            cert.ensure_left_overhangs(font,&ids);
        }
    }
}
