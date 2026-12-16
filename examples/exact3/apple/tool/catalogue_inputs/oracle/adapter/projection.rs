// The common and package documents borrow one render buffer. Names
// borrow the reader's decoded strings. The event tape dies on return.
struct LockProjection {
    docs: Vec<u8>,
    text: Vec<u8>,
    fields: Vec<ci::AtSpan>,
    status: u32,
}
impl LockProjection {
    fn growth(n:usize)->usize{
        n.saturating_mul(2).clamp(1,u32::MAX as usize)
    }
    fn parse(bytes:&[u8])->Result<Self>{
        std::str::from_utf8(bytes).map_err(|error|error.to_string())?;
        let mut events=vec![0;(16*(bytes.len()/8+2)).min(u32::MAX as usize)];
        let mut text=vec![0;bytes.len()];
        let mut docs=vec![0;(bytes.len()+64).min(u32::MAX as usize)];
        let mut fields=vec![Default::default();bytes.len()/8+5];
        loop {
            let reply=ci::at_catalogue_project_lock(bytes,&mut events,&mut text,&mut docs,&mut fields).unwrap();
            match reply {
                -1=>{
                    let next=(Self::growth(events.len()),Self::growth(text.len()));
                    if next==(events.len(),text.len()){return Err("lock scratch exceeds ABI range".into())}
                    events.resize(next.0,0);
                    text.resize(next.1,0);
                }
                -2 if docs.len()<u32::MAX as usize=>docs.resize(Self::growth(docs.len()),0),
                -3 if fields.len()<u32::MAX as usize=>fields.resize(Self::growth(fields.len()),Default::default()),
                n if n>0=>{
                    let used=n as u32 as usize;
                    if used>fields.len() || used%4!=1 {return Err("invalid projected lock ranges".into())}
                    fields.truncate(used);
                    return Ok(Self{docs,text,fields,status:(n>>32) as u32})
                }
                _=>return Err("invalid lock projection".into()),
            }
        }
    }
    fn view(bytes:&[u8],s:ci::AtSpan)->&[u8]{
        &bytes[s.start as usize..][..s.length as usize]
    }
    fn common(&self)->&[u8]{Self::view(&self.docs,self.fields[0])}
    fn records(&self)->impl Iterator<Item=(&str,&str,&str,&[u8])>{
        let field=|s|std::str::from_utf8(Self::view(&self.text,s)).unwrap();
        self.fields[1..].chunks_exact(4).map(move |r|
            (field(r[0]),field(r[1]),field(r[2]),Self::view(&self.docs,r[3])))
    }
    fn error(&self)->String{
        match self.status {
            1=>"invalid Cargo.lock package".into(),
            2=>"archive Cargo.lock package lacks a valid name".into(),
            3=>"archive Cargo.lock package lacks a valid version".into(),
            4=>"archive Cargo.lock package lacks a valid source".into(),
            5=>"archive Cargo.lock lacks its package records".into(),
            6=>format!("read archive Cargo.lock: {}",std::str::from_utf8(self.common()).unwrap()),
            _=>"invalid lock projection".into(),
        }
    }
}
