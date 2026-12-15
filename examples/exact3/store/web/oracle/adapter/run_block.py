"""Map page loans, block storage and native row tags to K."""
def change_blocks(src,forward,replace):
    path=src/"run.rs"
    s=forward(path.read_text(),{
        "data_bytes":"k::sw_run_data_bytes(self.index_at).unwrap()",
        "top":"""let i=k::sw_path_slot(self.len as u32,false).unwrap();
            self.steps.get_mut(i as usize)?.as_mut()""",
        "push":"""let i=k::sw_path_slot(self.len as u32,true).unwrap();
            if i!=u32::MAX {
                self.steps[i as usize]=Some((page,at));
                self.len=i as usize+1;
            }""",
        "pop":"""self.len=k::sw_path_slot(self.len as u32,false).unwrap() as usize;
            self.steps[self.len]=None;""",
        "next":"""let mut n=len as u32;
            let mut range=[0;2];
            loop{
                n=k::sw_path_slot(n,false).unwrap();
                let (page,at)=self.steps.get(n as usize)?.as_ref()?;
                if k::sw_path_key(&page.entries,*at as u32,page.level as u32,&mut range).unwrap(){
                    return Some(&page.entries[range[0] as usize..range[1] as usize])
                }
            }""",
        "block":"""let i=k::sw_path_slot(self.len as u32,false).unwrap();
            let (page,at)=self.steps.get(i as usize)?.as_ref()?;
            if !k::sw_path_leaf(page.level as u32).unwrap(){return None}
            Some((entry(&page.entries,*at,page.level)?.0,self.next(self.len)))""",
    })
    path.write_text(s.replace("leaf!(page.level)","k::sw_path_leaf(page.level as u32).unwrap()")
                     .replace("leaf!(child.level)","k::sw_path_leaf(child.level as u32).unwrap()"))
    path=src/"run/build.rs"
    s=replace(path.read_text(),"push","""#[cfg(test)]
        let _part=crate::checks::span(crate::checks::Part::Blocks);
        self.add_row(key,value,hash,wide,false);""",1)
    s=forward(s,{
        "finish":"self.seal_row(at,tree,wide,false)",
        "entry":"""let f=self.row_range(index);
            let value=self.entries[index].2.map(|_|&self.bytes[f[1] as usize..f[2] as usize]);
            (&self.bytes[f[0] as usize..f[1] as usize],value)""",
    })
    path.write_text(s+"""
impl DataBlock {
    pub(super) fn row_range(&self,index:usize)->[u32;4]{
        let (start,key,value,_)=self.entries[index];
        #[cfg(unix)]
        let mask=TAG;
        #[cfg(not(unix))]
        let mask=0usize;
        let mut f=[0;4];
        assert!(k::sw_block_range(&mut f,self.bytes.len() as u32,start as u64,mask as u64,
            key as u32,value.map_or(u32::MAX,|n|n as u32)).unwrap());
        f
    }
}
impl BlockBuilder {
    pub(super) fn add_row(&mut self,key:&[u8],value:Option<&[u8]>,hash:Option<u32>,wide:Option<&Wide>,pointed:bool){
        let start=self.bytes.len();
        let data=value.unwrap_or_default();
        let end=k::sw_block_space(start as u32,key.len() as u32,data.len() as u32).unwrap();
        assert_ne!(end,u32::MAX);
        self.bytes.resize(end as usize,0);
        let hash=hash.unwrap_or_else(||hashed(key,wide));
        assert!(k::sw_block_add(&mut self.bytes[start..],&mut self.filter,key,data,value.is_none(),pointed,hash).unwrap());
    }
    pub(super) fn seal_row(mut self,at:u64,tree:&mut Tree,wide:Option<&Wide>,part:bool)->Result<Vec<u8>,Refusal>{
        #[cfg(test)]
        let _part=crate::checks::span(crate::checks::Part::Checksum);
        let sum=checksum_by(wide,&self.bytes);
        self.bytes.resize(self.bytes.len()+CHECKSUM,0);
        let mut named=[0;20];
        let field=k::sw_block_finish(&mut self.bytes,&self.filter,sum,part,&mut named).unwrap();
        #[cfg(test)]
        drop(_part);
        if field==u32::MAX{return Err(damage("missing first run block entry"))}
        let first=&self.bytes[ENTRY_HEADER..][..(field as u16) as usize];
        let n=FILTER+CHECKSUM*(field>>16) as usize;
        tree.push(first,at,self.bytes.len(),&named[..n]);
        Ok(self.bytes)
    }
}
""")
    path=src/"run/levels.rs"
    path.write_text(forward(path.read_text(),{
        "finish_part":"self.seal_row(at,tree,wide,true)",
        "push_pointer":"self.add_row(key,Some(pointer),hash,wide,true);",
        "pointer":"self.index.is_some_and(|index|self.data.row_range(index)[3]!=0)",
    }))
