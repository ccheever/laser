"""Forward the run index in the scratch workspace."""
from pathlib import Path


def change_run(src,forward,replace):
    path=src/"run.rs"
    text=path.read_text()+"\nuse crate::k;\n"
    text=text[:text.index("/// The six bits")]+text[text.index("fn mark("):]
    text=text.replace("    a.cmp(b)","    k::sw_run_order(a,b).unwrap().cmp(&0)")
    text=forward(text,{
        "mark":"assert!(k::sw_run_mark(filter,hash).unwrap());",
        "admits":"k::sw_run_admits(filter,checksum_by(None,key)).unwrap()",
        "entry":"""let mut f=[0;7];
            if !k::sw_run_entry(entries,at.try_into().ok()?,level as u32,&mut f).unwrap(){return None;}
            Some((Entry{first:&entries[f[5] as usize..f[6] as usize],offset:f[0],length:f[1] as u32,
                 sum:f[2] as u32,filter:&entries[f[3] as usize..f[4] as usize]},f[6] as usize))""",
        "find":"""#[cfg(feature="observe")]
            let _part=span(Part::Index);
            let (mode,key)=match seek{Seek::First=>(0,&[][..]),Seek::Last=>(1,&[][..]),Seek::Key(key)=>(2,key)};
            let at=k::sw_run_find(&page.entries,page.level as u32,mode,0,key).unwrap();
            (at!=u32::MAX).then_some(at as usize)""",
        "beside":"""#[cfg(feature="observe")]
            let _part=span(Part::Index);
            let pos=k::sw_run_find(&page.entries,page.level as u32,if reverse{4}else{3},at as u32,&[]).unwrap();
            (pos!=u32::MAX).then_some(pos as usize)""",
        "payload":"""#[cfg(test)]
            let _part=crate::checks::span(crate::checks::Part::Checksum);
            #[cfg(feature="observe")]
            let _part=span(Part::Checksum);
            let end=k::sw_run_payload(bytes,false,0).unwrap();
            let data=bytes.get(..end as usize)?;
            if verify && k::sw_run_payload(bytes,true,checksum_by(wide,data)).unwrap()==u32::MAX{return None;}
            Some(data)""",
        "open":"""#[cfg(not(unix))]
            let lift=0;
            #[cfg(test)]
            let (unordered,unchecked)=(defect==Defect::UnorderedList,defect==Defect::UncheckedPage);
            #[cfg(not(test))]
            let (unordered,unchecked)=(false,false);
            let measured=files.len(file.number).map_err(file_error)?;
            let mut s=[0u64;10];
            let mut bytes=[0;BLOCK_BYTES];
            let mut n=0;
            loop {
                #[cfg(test)]
                if s[0]==3 && !unchecked { crate::checks::summed(false,n-CHECKSUM); }
                let op=k::sw_run_open(&mut s,&bytes[..n],file.length,measured,file.checksum,
                    newer.unwrap_or_else(|v|v),newer.is_err(),oldest,lift as u32,unordered,unchecked).unwrap();
                match k::outcome(op)? {
                    1=>{ n=s[2] as usize; files.read(file.number,s[1],&mut bytes[..n]).map_err(file_error)?; }
                    0=>{ let root=Page{entries:Rc::from(&bytes[..n-CHECKSUM]),offset:s[1],level:s[4] as usize};
                         return Ok(Self::new(file,(s[6] as usize,s[7],s[8],s[9]),s[3],root,cache)) }
                    _=>unreachable!()
                }
            }""",
    })
    start=text.index("    // A page of one entry")
    text=text[:start]+"""    let mut r=[0;4];
        if !k::sw_run_verify(entries,at,level as u32,index_at,first.unwrap_or_default(),next.unwrap_or_default(),
                 first.is_some(),next.is_some(),&mut r).unwrap(){return Err(invalid());}
        Ok((r[0] as usize,(r[1]!=0).then_some((r[2],r[3]))))
    """+text[text.index("\n}",start):]
    a=text.index("struct Cache {")
    b=text.index("impl Run {",a)
    text=text[:a]+Path(__file__).with_name("cache.rs").read_text()+"\n"+text[b:]
    text=replace(text,"keep","""let mut cache=self.cache.borrow_mut();
        assert!(k::sw_cache_limit(&mut cache.head,limit as u64).unwrap());
        cache.drive(None,false,false);""")
    a=text.index("        let cache = Cache {")
    text=text[:a]+"        let cache=Cache::new(cache);\n"+text[text.index("        Self {",a):]
    text=text.replace("cache.held)","cache.head.held as usize)").replace("self.cache.borrow().steps","self.cache.borrow().head.steps")
    path.write_text(text)
    path=src/"run/points.rs"
    text=replace(path.read_text(),"points",Path(__file__).with_name("points.rs").read_text())
    path.write_text(text)
    path=src/"run/build.rs"
    text=path.read_text()
    text=text[:text.index("/// An entry of a page")]+Path(__file__).with_name("build.rs").read_text()+"\n"+text[text.index("/// The most bytes the index"):]
    text=forward(text,{
        "index_bound":"k::sw_index_bound(blocks,key).unwrap()",
        "fits":"k::sw_build_fits(self.bytes.len() as u32,key.len() as u32,value.map_or(0,|v| v.len() as u32)).unwrap()",
        "append_checksum":"""#[cfg(test)]
            let _part=crate::checks::span(crate::checks::Part::Checksum);
            let sum=checksum_by(wide,bytes);
            bytes.resize(bytes.len()+CHECKSUM,0);
            assert!(k::sw_build_sum(bytes,sum).unwrap());
            sum""",
    })
    path.write_text(text)
    path=src/"run/levels.rs"
    text=replace(path.read_text(),"part","""let mut tree=Self::default();
        tree.state[7]=LIFT as u64;
        tree.wide=Some(wide);
        tree""")
    path.write_text(text)
    from adapter.pointers import change_levels
    change_levels(path,forward)
    from adapter.cursor import cursors
    cursors(src,forward,replace)
    from adapter.run_block import change_blocks
    change_blocks(src,forward,replace)
