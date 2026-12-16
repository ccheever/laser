        let mut pool=Vec::new();
        let mut ends=Vec::new();
        for s in design.tokens.iter().map(|t| &t.name.value).chain(self.literals.iter().map(|t| &t.0)){
            pool.extend_from_slice(s.as_bytes());
            ends.push(u32::try_from(pool.len()).unwrap());
        }
        let strict:Vec<_>=self.literals.iter().map(|t|u8::from(t.2)).collect();
        let bytes=self.literals.iter().map(|t|t.0.len()).sum::<usize>();
        let limit=bytes/6;
        let mut words=vec![0;2*bytes];
        let mut rows=vec![0;3*limit];
        let mut chosen=vec![0;limit];
        let counts=crate::ffi::cl_theme_scan_read(&pool,&ends,&strict,
            &mut vec![0;8*(design.tokens.len()+bytes)],&mut vec![0;bytes+1],
            &mut vec![0;bytes+1],&mut words,&mut rows,&mut vec![0;limit],
            &mut vec![0;limit],&mut vec![0;limit],&mut chosen).unwrap();
        if counts==u64::MAX-1 {panic!("start byte index is not a char boundary");}
        assert_ne!(counts,u64::MAX);
        let string=|p:&[u32]|String::from_utf8(pool[p[0] as usize..(p[0]+p[1]) as usize].to_vec()).unwrap();
        let mut said=Said{
            computed:self.computed,
            computed_measure:self.computed_measure,
            folded:self.folded.clone(),
            words:words[..(counts>>32) as usize*2].chunks_exact(2).map(string).collect(),
            ..Default::default()
        };
        for &i in &chosen[..counts as u32 as usize] {
            let r=&rows[i as usize*3..][..3];
            let (_,span,strict)=self.literals[r[2] as usize];
            said.synthetic.push(Synthetic{expr:string(r),span,strict});
        }
