from pathlib import Path
here=Path(__file__).parent

def change_blocks(src,forward,replace):
    p=src/"native/runs/blocks.rs"
    s=p.read_text()
    s=s[:s.index('    /// Each block by its file')]+"""    held:Pins,
"""+s[s.index('    tick: u64,',s.index('struct Blocks')):]
    s=s.replace('fn remove(&mut self, place: Place)','fn remove(&mut self, link:u32)')
    s=s.replace('allocated(self.bytes().len())','chunk(self.bytes().len())')
    s=s.replace('self.charged + ROOTS + CHECKED + allocated(LONGEST) + ENTRY > self.limit()',
        '!k::sw_block_upgrade(self.charged as u64,ROOTS as u64,CHECKED as u64,(chunk(LONGEST)+ENTRY) as u64,self.limit() as u64).unwrap()')
    s=forward(s,{
        "hit":"""let link=self.held.number(&place);
            if link==0{return Ok(None)}
            let held=self.held.loans[link as usize-1].as_ref().unwrap();
            if held.data.bytes().len()!=length{return Ok(None)}
            check()?;
            self.tick+=1;
            let held=self.held.bump(link);
            held.tick=self.tick;
            Ok(Some(held))""",
        "insert":(here/"block_insert.rs").read_text(),
        "remove":"""let held=self.held.take(link);
            self.charged-=held.data.charge();
            self.layouts-=usize::from(matches!(held.data,Data::Pointers(_)));""",
        "forget":"""let mut after=0;
            loop {
                after=k::sw_block_gone(self.held.nodes.as_flattened(),after,file,within.start,within.end).unwrap();
                if after==0{break}
                self.remove(after);
            }""",
        "retired":"""self.held.nodes.iter().filter(|row|row[0]!=0 && !listed((row[0]-1) as u32)).count()"""
    })
    p.write_text(s+'\n'+(here/"block_map.rs").read_text())
