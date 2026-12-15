def change_walk(src,forward,replace):
    path=src/"native/runs/read/chain.rs"
    s=path.read_text()
    start=s.index("                let at = if self.reverse")
    end=s.index("            Source::Table(walk)",start)
    s=s[:start]+"""                let at=crate::k::sw_walk_part(parts.len() as u32,*next as u32,self.reverse).unwrap();
                *next+=1;
                Ok(parts.get(at as usize).cloned())
            }
"""+s[end:]
    start=s.index("                let outside = if self.reverse")
    end=s.index("                    let Source::Listed",start)
    s=s[:start]+"""                let (bound,edge)=if self.reverse{(bounds.0,&part.last)}else{(bounds.1,&part.first)};
                let (kind,key)=walk_bound(bound);
                if crate::k::sw_walk_outside(edge,key,kind,self.reverse).unwrap(){
                    self.ended=true;
                    break;
                }
                let op=crate::k::sw_walk_open(bounded,
                    bounded && parts.opened.borrow().contains_key(&(part.file,part.offset)),
                    part.length as u64,if bounded{parts.read_room()}else{0},
                    if bounded{parts.header_read(part.file)}else{0}).unwrap();
                if op==0 {
                    parts.read_stalled.set(true);
"""+s[end:]
    s=s.replace("if bounded && u64::from(part.length) > super::super::budget::READ_BYTES","if op==2")
    start=s.index("                match cursor.entry()")
    end=s.index("            self.open = None;",start)
    s=s[:start]+"""                if let Some((key,_))=cursor.entry(){
                    let (lower,lo)=walk_bound(within.0);
                    let (upper,hi)=walk_bound(within.1);
                    match crate::k::sw_walk_entry(key,lo,hi,lower,upper,self.reverse).unwrap(){
                        1=>break,
                        2=>{cursor.advance();continue},
                        0=>(),
                        _=>unreachable!()
                    }
                }
            }
"""+s[end:]
    s=s.replace("self.range_left -= 1;","self.range_left=crate::k::sw_walk_advance(self.range_left as u32).unwrap() as usize;")
    s=s.replace("sums.stretch.min(sums.deletes)","crate::k::sw_walk_adjacent(sums.stretch,sums.deletes).unwrap()")
    path.write_text(s+"""
fn walk_bound(b:Bound<&[u8]>)->(u32,&[u8]){
    match b{Bound::Unbounded=>(0,&[]),Bound::Included(k)=>(1,k),Bound::Excluded(k)=>(2,k)}
}
""")
    path=src/"native/runs/write.rs"
    s=path.read_text()
    s=s.replace("    put: bool,","").replace("            put: false,","")
    start=s.index("        match (value, pointer)")
    end=s.index("        Ok(())",start)
    s=s[:start]+"""        let named=match (value,pointer){
            (Some(b),true)=>{
                let named=super::values::Pointer::decode(b)?;
                self.summary.push((named.file,named.length));
                self.block.push_pointer(key,b,hash,Some(&self.wide));
                (named.file,named.length)
            }
            _=>{self.block.push(key,value,hash,Some(&self.wide));(0,0)}
        };
        let p=&mut self.part;
        let mut state=[p.rows,p.deletes,p.stretch,p.leading_deletes,self.run,p.values,p.named,self.max_key as u64];
        if crate::k::sw_writer_row(&mut state,key.len() as u32,value.is_none(),pointer,named.0,named.1).unwrap(){
            p.first=key.to_vec();
        }
        p.last.clear();
        p.last.extend_from_slice(key);
        [p.rows,p.deletes,p.stretch,p.leading_deletes,self.run,p.values,p.named,_]=state;
        self.max_key=state[7] as usize;
"""+s[end:]
    path.write_text(s)
