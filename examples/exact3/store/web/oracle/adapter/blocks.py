from pathlib import Path
here=Path(__file__).parent

def change_blocks(src,forward,replace):
    p=src/"native/runs/blocks.rs"
    s=p.read_text()
    s=s[:s.index('    /// Each block by its file')]+"""    held:Pins,
"""+s[s.index('    tick: u64,',s.index('struct Blocks')):]
    s=s.replace('fn remove(&mut self, place: Place)','fn remove(&mut self, link:u32, evicted:bool)')
    # The unmodified allocation tests inspect the Rust constants.
    for decl in ["const CHECKED:", "const ROOTS:", "const ENTRY:", "const fn node_bytes", "const fn allocated"]:
        s=s.replace(decl,"#[cfg(test)]\n"+decl)
    s=s.replace("if block.offset.saturating_add(u64::from(block.length)) > length {",
        "if !k::sw_block_extent(block.offset,block.length as u64,length).unwrap(){")
    a=s.index("        if !self\n            .held")
    b=s.index("        let Some(held) = self.hit",a)
    s=s[:a]+"""        let loan=self.held.get(&place);
        if !k::sw_block_read(loan.map_or(0,|h|h.data.bytes().len() as u64),block.length as u64,loan.is_some(),true,loan.is_some_and(|h|matches!(h.data,Data::Pointers(_)))).unwrap(){
            return Ok(false);
        }
"""+s[b:]
    s=forward(s,{
        "get":"""let Some(held)=self.hit(place,out.len(),check)? else{return Ok(false)};
            Ok(k::sw_block_copy(held.data.bytes(),out).unwrap())""",
        "charge":"""k::sw_block_cost(self.bytes().len() as u64,&costs(),matches!(self,Data::Pointers(_)),cfg!(target_vendor="apple")).unwrap() as usize""",
        "limit":"""#[cfg(any(test,feature="observe"))]
            let limit=self.limit;
            #[cfg(not(any(test,feature="observe")))]
            let limit=0;
            k::sw_block_limit(limit as u64).unwrap() as usize""",
        "checked":"""let [roots,entry,checked]=costs();
            if !k::sw_block_upgrade(self.charged as u64,roots,checked,chunk(LONGEST) as u64+entry,self.limit() as u64).unwrap(){return;}
            let Some(Held{data,..})=self.held.get_mut(&place) else{return};
            let Data::Raw(bytes)=data else{return};
            if !k::sw_block_read(bytes.len() as u64,block.length as u64,true,false,false).unwrap(){return;}
            if let Some(rows)=crate::run::PointerRows::checked(block,bytes){
                *data=Data::Pointers(Box::new(Checked{bytes:std::mem::take(bytes),rows}));
                self.event(2,0,false);
            }""",
        "hit":"""let link=self.held.number(&place);
            if link==0{return Ok(None)}
            let held=self.held.loans[link as usize-1].as_ref().unwrap();
            if !k::sw_block_read(held.data.bytes().len() as u64,length as u64,true,false,false).unwrap(){return Ok(None)}
            check()?;
            self.event(0,0,false);
            let held=self.held.bump(link);
            held.tick=self.tick;
            Ok(Some(held))""",
        "insert":(here/"block_insert.rs").read_text(),
        "remove":"""let held=self.held.take(link);
            self.event(if evicted{5}else{4},held.data.charge(),matches!(held.data,Data::Pointers(_)));""",
        "forget":"""let mut after=0;
            loop {
                after=k::sw_block_gone(self.held.nodes.as_flattened(),after,file,within.start,within.end).unwrap();
                if after==0{break}
                self.remove(after,false);
            }""",
        "retired":"""let mut state=[0;3];
            let mut named=false;
            while k::sw_block_unlisted(self.held.nodes.as_flattened(),&mut state,named).unwrap(){
                named=listed(state[1]);
            }
            state[2] as usize"""
    })
    p.write_text(s+'\n'+(here/"block_map.rs").read_text()+(here/"block_charge.rs").read_text())
