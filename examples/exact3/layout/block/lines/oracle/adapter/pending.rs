fn drive(a:Input)->Output{
    let row=a.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>();
    let mut v=[0;32];
    assert!(lb_native::lb_lines_call(&row,&mut v).unwrap());
    v
}
fn u(x:u32)->U{U::from_raw(x as i32)}
fn pt(x:&[u32])->LayoutPoint{point(u(x[0]),u(x[1]))}
fn edges(x:&[u32])->LayoutSides{LayoutSides{top:u(x[0]),right:u(x[1]),bottom:u(x[2]),left:u(x[3])}}
fn layout_rect(x:&[u32])->LayoutRect{LayoutRect{x:u(x[0]),y:u(x[1]),width:u(x[2]),height:u(x[3])}}
fn words(l:&LineRecord,span:Output)->Vec<u32>{
    let mut v=vec![l.bytes.start as u32,l.bytes.end as u32,l.source.start as u32,l.source.end as u32,
        w(l.origin.x),w(l.origin.y),w(l.height),w(l.baseline),w(l.used),l.forced as u32];
    v.extend(l.selection_extension.as_ref().map_or([0;4],|e|[1,e.source.start as u32,e.source.end as u32,w(e.advance)]));
    v.extend([w(l.inline_extent[0]),w(l.inline_extent[1]),l.glyphs.len() as u32,l.text_ranges.len() as u32,l.atomics.len() as u32]);
    for g in &l.glyphs[span[0] as usize..span[1] as usize]{
        v.extend([g.glyph.id,g.glyph.cluster,g.face,g.glyph.advance.to_bits(),g.glyph.x_offset.to_bits(),g.glyph.y_offset.to_bits(),
            g.source.start as u32,g.source.end as u32,w(g.position.x),w(g.position.y)]);
    }
    for t in &l.text_ranges[span[2] as usize..span[3] as usize]{
        v.extend([t.character as u32,t.source.start as u32,t.source.end as u32,w(t.position.x),w(t.position.y),w(t.width)]);
    }
    for a in &l.atomics[span[4] as usize..span[5] as usize]{
        v.extend([a.node.index,a.node.generation,a.source.start as u32,a.source.end as u32]);
        v.extend(overflow_words(a.bounds));
    }
    v
}
impl Pending{
    fn digest(&self)->u64{lb_native::lb_pending_finish(&self.hash).unwrap()}
    fn describe(&self)->Output{
        drive(form(&[11,self.chunks.len() as u32,self.chunks.last().map_or(0,Vec::len) as u32]))
    }
    fn hash_some(&mut self,lines:u32,parts:u32,glyphs:bool){
        self.hash[6]=parts;
        loop{
            let i=self.hash[2];
            let action=drive(form(&[14,lines,i,self.hash[6],glyphs as u32]));
            if action[0]==0{return}
            let l=&self.chunks[action[1] as usize][action[2] as usize];
            let span=drive(form(&[28,i,self.hash[3],self.hash[4],l.glyphs.len() as u32,l.text_ranges.len() as u32,
                l.atomics.len() as u32,self.hash[6],(action[0]==1) as u32]));
            assert!(lb_native::lb_pending_hash(&words(l,span),action[0]==1,&mut self.hash).unwrap());
            if action[0]==2{return}
        }
    }
    fn written(&mut self)->Output{
        let d=self.describe();
        self.hash_some(d[1],d[2],true);
        d
    }
}
impl PendingLines for Pending{
    fn push(&mut self,record:LineRecord){
        let d=self.written();
        if d[0]!=0{self.chunks.push(Vec::with_capacity(d[0] as usize));}
        self.chunks.last_mut().unwrap().push(record);
    }
    fn last_mut(&mut self)->&mut LineRecord{
        self.written();
        self.chunks.last_mut().expect("a line is being written").last_mut().expect("a chunk holds a line")
    }
    fn publish(&mut self,arena:&FragmentArena,budget:&mut Budget)->Option<LinesId>{
        let mut phase=if self.lookup.is_some(){4}else if self.gather.is_some(){2}else{0};
        loop{
            let (n,moved)=self.gather.as_ref().map_or_else(||(self.describe()[1],0),|(list,_)|(list.capacity() as u32,list.len() as u32));
            let d=drive(form(&[12,phase,n,self.hash[2],moved,budget.remaining,budget.spent]));
            budget.remaining=d[2];budget.spent=d[3];
            match d[0]{
                0=>return None,
                1=>{self.hash_some(n,d[1],false);phase=d[4];}
                2=>{
                    let list=self.chunks.pop().unwrap_or_default();
                    self.lookup=Some(LineIntern::lb_hashed(list,self.digest()));
                    phase=4;
                }
                3=>{
                    self.gather=Some((Vec::with_capacity(n as usize),core::mem::take(&mut self.chunks).into_iter().flatten()));
                    phase=2;
                }
                4=>{
                    let (list,rest)=self.gather.as_mut().unwrap();
                    list.extend(rest.by_ref().take(d[1] as usize));
                    phase=3;
                }
                5=>{
                    if let Some((list,_))=self.gather.take(){
                        self.lookup=Some(LineIntern::lb_hashed(list,self.digest()));
                    }
                    return arena.poll_lines(self.lookup.as_mut().unwrap(),budget)
                }
                _=>unreachable!()
            }
        }
    }
    fn retire(&mut self,arena:&FragmentArena){
        let d=drive(form(&[13,self.chunks.len() as u32,self.gather.is_some() as u32,self.lookup.is_some() as u32]));
        if d[0]!=0{arena.retire_values(core::mem::take(&mut self.chunks).into_iter().flatten());}
        if d[1]!=0{let (list,rest)=self.gather.take().unwrap();arena.retire_values(list);arena.retire_values(rest);}
        if d[2]!=0{if let Some(v)=self.lookup.take().and_then(LineIntern::into_records){arena.retire_values(v);}}
    }
    fn shift_one(&mut self,i:&mut usize,j:&mut usize,dy:U)->bool{
        let d=drive(form(&[15,self.describe()[1],*i as u32]));
        if d[0]!=0{self.hash=[0;7];}
        if d[1]==0{return false}
        let l=&mut self.chunks[d[2] as usize][d[3] as usize];
        let mut r=part_input(*i,*j,l,dy);
        let select=drive(r);
        let k=select[4] as usize;
        let y=match select[3]{
            0=>&mut l.origin.y,
            1=>&mut l.glyphs[k].position.y,
            2=>&mut l.text_ranges[k].position.y,
            3=>&mut l.atomics[k].bounds.y,
            _=>unreachable!()
        };
        r[7]=w(*y);
        let v=drive(r);
        *i=v[0] as usize;*j=v[1] as usize;*y=u(v[2]);true
    }
}
