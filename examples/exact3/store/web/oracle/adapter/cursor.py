from pathlib import Path
here=Path(__file__).parent

def cursors(src,forward,replace):
    path=src/"run/build.rs"
    s=forward(path.read_text(),{
        "lacks":"k::sw_cursor_lacks(self.index.is_some(),self.done).unwrap()",
        "advance":"""if let Some(index)=self.index{
            let at=k::sw_cursor_index(self.data.len().try_into().unwrap(),index.try_into().unwrap(),self.reverse,false).unwrap();
            self.index=(at!=u32::MAX).then_some(at as usize);
            if k::sw_cursor_drop(at,self.cached).unwrap(){self.data=DataBlock::default();}
        }"""
    })
    start=s.index("        let key = |bound|")
    end=s.index("        #[cfg(test)]\n        if defect == Defect::ExtraRangeBlock",start)
    s=s[:start]+(here/"cursor.rs").read_text()+s[end:]
    s=s.replace("self.index = Some(if reverse { self.data.len() - 1 } else { 0 });","""let at=k::sw_cursor_index(self.data.len().try_into().unwrap(),0,reverse,true).unwrap();
        self.index=(at!=u32::MAX).then_some(at as usize);""")
    path.write_text(s)
    path=src/"run.rs"
    s=path.read_text()
    start=s.index("        while path.len > 1")
    end=s.index("        let Some((page, at)) = path.top()",start)
    s=s[:start]+"""        let key=if let Seek::Key(k)=seek{Some(k)}else{None};
        loop {
            let upper=if key.is_some() && path.len>1 {path.next(path.len-1)}else{None};
            match k::sw_run_path(path.len as u32,key.is_some(),upper.is_some(),key.unwrap_or_default(),upper.unwrap_or_default()).unwrap(){
                1=>{path.push(self.root.clone(),0);break}
                2=>break,
                3=>path.pop(),
                _=>unreachable!()
            }
        }
"""+s[end:]
    s=s.replace("if leaf!(page.level) {\n                    return Ok(true);","if k::sw_run_descend(true,false,false,leaf!(page.level)).unwrap()==3 {\n                    return Ok(true);")
    s=s.replace("let at = find(&child, seek).ok_or_else(invalid)?;","""let at=find(&child,seek);
            if k::sw_run_descend(at.is_some(),false,true,leaf!(child.level)).unwrap()==u32::MAX {return Err(invalid())}
            let at=at.unwrap();""")
    s=s.replace("if let Some(beside) = beside(page, *at, reverse) {\n                *at = beside;", """let next=beside(page,*at,reverse);
            if k::sw_run_descend(next.is_some(),true,false,leaf!(page.level)).unwrap()!=1{
                *at=next.unwrap();""")
    path.write_text(s)
    s=replace(s,"read_entries",(here/"run_read.rs").read_text())
    start=s.index("        if length > bytes.len()")
    end=s.index("            // A growing block",start)
    s=s[:start]+"""        let size=k::sw_run_buffer(bytes.len().try_into().unwrap(),block.length,cached).unwrap() as usize;
        if size!=bytes.len(){
            #[cfg(feature="observe")]
            let _part=span(Part::Buffer);
"""+s[end:]
    path.write_text(s)
    path=src/"run/levels.rs"
    path.write_text(replace(path.read_text(),"load_forward",(here/"forward.rs").read_text()))
    path=src/"run.rs"
    s=replace(path.read_text(),"page",(here/"run_page.rs").read_text())
    start=s.index("        Ok(if block.length as usize > BLOCK_BYTES")
    end=s.index("\n    }",start)
    s=s[:start]+"""        let hash=if block.length as usize>BLOCK_BYTES{0}else{checksum_by(None,key)};
        Ok(k::sw_run_possible(block.first,key,block.length,block.filter,hash).unwrap())"""+s[end:]
    start=s.index("                while let Some((key, position))")
    end=s.index("            },\n            #[cfg(test)]",start)
    s=s[:start]+(here/"run_answer.rs").read_text()+s[end:]
    s=s.replace("large.copy_within(range, 0);","assert!(k::sw_run_compact(&mut large,range.start as u32,size as u32).unwrap());")
    path.write_text(s)
