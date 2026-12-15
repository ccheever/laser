    fn tag(p:&Piece)->u64{
        match p.marker{
            None=>0,Some(ItemKind::InlineBoxStart{..})=>1,Some(ItemKind::InlineBoxEnd{..})=>2,_=>3
        }
    }
    pub fn apply(&mut self,e:&EditReceipt){
        let rows:Vec<_>=self.pieces.iter().map(|p|[p.source.start as u64,p.source.end as u64,p.style as u64,Self::tag(p)]).collect();
        let mut dest=vec![[0u64;4];2*rows.len()+1];
        let n=engine_k::te_splice(rows.as_flattened(),dest.as_flattened_mut(),e.range.start as u64,e.range.end as u64,e.new_text.len()as u64).unwrap();
        assert!(n>=0);
        self.pieces=dest[..n as usize].iter().map(|&[a,b,style,handle]|Piece{
            source:a as usize..b as usize,
            style:style as usize,
            marker:if handle==0{None}else{self.pieces[handle as usize-1].marker.clone()}
        }).collect();
    }
    pub fn window(&self,result:&mut Items,source:&str,range:Range<usize>){
        let mut pair=[0u64;2];
        for p in &self.pieces{
            let code=engine_k::te_clip_piece(p.source.start as u64,p.source.end as u64,Self::tag(p),range.start as u64,range.end as u64,source.len()as u64,&mut pair).unwrap();
            if code==0{continue}
            assert_eq!(code,1);
            let (a,b)=(pair[0]as usize,pair[1]as usize);
            if let Some(kind)=&p.marker{result.push(kind.clone(),a..b,p.style);}
            else{result.push_text(&source[range.start+a..range.start+b],a,p.style);}
        }
    }
}
