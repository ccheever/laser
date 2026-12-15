def change_levels(path,forward):
    text=path.read_text()
    text=text[:text.index("#[cfg(unix)]\nfn cut(")]+text[text.index("#[cfg(unix)]\nimpl Run {"):]
    text=forward(text,{
        "flagged":"k::sw_part_flagged(bytes,64).unwrap()",
        "bound":"k::sw_part_bound(run.root.level as u32,block.sum,bytes,cfg!(feature=\"observe\")).unwrap()",
        "pointer_tag":"if k::sw_part_flagged(left,run.root.level as u32).unwrap(){TAG}else{0}",
        "part_entry":"read_row(bytes,run.root.level as u32)",
        "any_entry":"read_row(bytes,64)",
        "push_pointer":"""let start=self.bytes.len();
            self.bytes.resize(start+ENTRY_HEADER+key.len()+pointer.len(),0);
            assert_ne!(k::sw_part_put(&mut self.bytes[start..],key,pointer).unwrap(),0);
            mark(&mut self.filter,hash.unwrap_or_else(||hashed(key,wide)));""",
        "index_read_bound":"k::sw_index_read_bound(self.root.level as u32,false).unwrap()",
        "open_read_bound":"k::sw_index_read_bound(0,true).unwrap()",
        "checked":"""let n=k::sw_pointer_check(bytes).unwrap();
            let key_bytes=std::num::NonZeroU16::new(n as u16)?;
            Some(Self{key_bytes,filter:block.filter.try_into().expect("a leaf filter")})""",
        "matches":"""k::sw_pointer_matches(bytes,block.filter,&self.filter,block.first,next.unwrap_or_default(),
                 self.key_bytes.get().into(),run.max_key as u32,run.root.level as u32,block.sum,
                 next.is_some(),cfg!(feature="observe")).unwrap()""",
        "load":"""let key=u32::from(self.key_bytes.get());
            data.entries.clear();
            loop{
                let pos=k::sw_pointer_start(key,bytes.len() as u32,data.entries.len() as u32).unwrap();
                if pos==u32::MAX{break}
                data.entries.push((pos as usize|TAG,key as usize,Some(POINTER),None));
            }
            data.bytes.clear();
            data.bytes.extend_from_slice(bytes);""",
        "answer":"""for (asked,position) in group{
                let at=k::sw_pointer_answer(bytes,asked,self.key_bytes.get().into()).unwrap();
                if at!=u32::MAX{
                    answers[*position]=Some(bytes[at as usize..][..POINTER].to_vec());
                    *position=k::sw_pointer_mark(*position as u64,POINTED as u64).unwrap() as usize;
                }
            }""",
        "limit_block":"""if self.index.is_none(){return 0}
            let (lower,lo)=to_mode(lo_bound);
            let (upper,hi)=to_mode(hi_bound);
            let mut c=[0;8];
            let mut key=&[][..];
            while k::sw_run_interval(&mut c,self.data.len() as u32,lower,upper,lo,hi,key,self.reverse,self.done).unwrap()==1{
                key=self.data.entry(c[3] as usize).0;
            }
            self.index=(c[6]!=u32::MAX).then_some(c[6] as usize);
            self.done=c[7]!=0;
            (c[5]-c[4]) as usize""",
    })
    path.write_text(text+"""
#[cfg(unix)]
fn read_row<'a>(bytes:&mut &'a [u8],level:u32)->Option<(&'a [u8],Option<&'a [u8]>)>{
    let mut f=[0;2];
    let n=k::sw_part_entry(bytes,level,&mut f).unwrap() as usize;
    if n==0{return None}
    let end=ENTRY_HEADER+f[0] as usize;
    let key=&bytes[ENTRY_HEADER..end];
    let value=(f[1]!=u32::MAX).then(||&bytes[end..n]);
    *bytes=&bytes[n..];
    Some((key,value))
}

#[cfg(unix)]
fn to_mode(bound: Bound<&[u8]>)->(u32,&[u8]){
    match bound{Bound::Unbounded=>(0,&[]),Bound::Included(k)=>(1,k),Bound::Excluded(k)=>(2,k)}
}
""")
