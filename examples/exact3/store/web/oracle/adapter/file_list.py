def change_list(src,forward,replace):
    path=src/"native/runs/mod.rs"
    s=forward(path.read_text(),{
        "stated_end":"crate::k::sw_file_stated(self.end,self.values).unwrap()",
        "stated":"""Self{number,id,referenced,end:crate::k::sw_file_end(stated).unwrap(),values:crate::k::sw_file_kind(stated).unwrap()}"""
    })
    s=s.replace("list_bytes: BTreeMap<u32, u64>", "list_bytes: list::Ledger")
    path.write_text(s.replace("list_bytes: BTreeMap::new()", "list_bytes: list::Ledger::default()"))
    path=src/"native/runs/hold.rs"
    path.write_text(path.read_text().replace("list_bytes: BTreeMap<u32, u64>", "list_bytes: super::list::Ledger"))
    path=src/"native/runs/list.rs"
    s=forward(path.read_text(),{
        "encode":"""let words=items.iter().map(|item|match *item{
            Item::File(f)=>[f.number as u64,f.id,f.stated_end(),f.referenced],
            Item::Child{first,at}=>[first as u64,at.file as u64,at.offset,at.checksum as u64]
        }).collect::<Vec<_>>();
        let mut b=vec![0;PAGE];
        assert!(crate::k::sw_list_encode(level,store as u64,(store>>64) as u64,words.as_flattened(),&mut b).unwrap());
        b""",
        "reseal":"assert!(crate::k::sw_list_seal(page).unwrap());",
        "decode":"""let mut words=[[0;4];INNER];
        #[cfg(any(test,feature="observe"))]
        let skip=trust==Trust::SumOnly;
        #[cfg(not(any(test,feature="observe")))]
        let skip=false;
        let n=crate::k::sw_list_decode(b,level,store as u64,(store>>64) as u64,at.checksum,skip,words.as_flattened_mut()).unwrap() as usize;
        if n==0{return Err(damage("a run-file list page is damaged or not this store's"))}
        Ok(words[..n].iter().map(|&[a,b,c,d]|if level==0{
            Item::File(RunFile::stated(a as u32,b,c,d))
        }else{
            Item::Child{first:a as u32,at:Ref{file:b as u32,offset:c,checksum:d as u32}}
        }).collect())"""
    })
    s=s.replace("!pool.is_empty() && pool.len() < most / 4","crate::k::sw_list_small(level,pool.len() as u32).unwrap()")
    s=s.replace("!pool.is_empty()\n        && pool.len() < most / 4","crate::k::sw_list_small(level,pool.len() as u32).unwrap()")
    start=s.index("    if pool.is_empty()")
    end=s.index("    for items in pool.chunks(each)",start)
    s=s[:start]+"""    let each=crate::k::sw_list_pack(level,pool.len() as u32).unwrap() as usize;
    if each==0{return Ok(())}
"""+s[end:]
    from pathlib import Path
    here=Path(__file__).parent
    s=forward(s,{
        "holds":(here/"list_hold.rs").read_text(),
        "read":(here/"list_read.rs").read_text(),
        "regroup":(here/"list_regroup.rs").read_text(),
        "live":"self.list_bytes.live(f)",
        "listed":"self.list_bytes.record(&tree); self.listed=tree;",
        "count_list":"""#[cfg(any(test,feature="observe"))]{
            let mut counts=self.counts.get();
            assert!(crate::k::sw_list_work(&mut counts.list,_bytes,_files as u64).unwrap());
            self.counts.set(counts);
        }"""
    })
    start=s.index("        let kept: Vec<RunFile>")
    end=s.index("        // Seeded: a publication",start)
    s=s[:start]+(here/"list_choose.rs").read_text()+s[end:]
    s=s.replace("if pages.len() == 1 {","if crate::k::sw_list_parent(level,pages.len() as u32).unwrap()==0 {")
    s=s.replace("if old == new || self.files.get(&old.file).is_none() {","""let address=|r:Ref|[r.file as u64,r.offset,r.checksum as u64];
        if !crate::k::sw_list_replace(&address(old),&address(new),self.files.contains_key(&old.file)).unwrap() {""")
    path.write_text(s+"\n"+(here/"list_ledger.rs").read_text())
