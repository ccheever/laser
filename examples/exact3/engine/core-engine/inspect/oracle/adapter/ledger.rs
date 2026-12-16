// The generated rows and byte loans are authoritative. The public
// Detail is the owned Rust representation required by detail() -> &Detail.
#[derive(Default)]
struct History {
    state: k::CeInspectLedger,
    turns: Vec<u64>,
    rows: Vec<k::CeInspectEntry>,
    grants: Vec<Option<Payload>>,
}
#[derive(Default)]
struct Payload {
    text: Vec<u8>,
    cells: Vec<k::CeSpan>,
    public: Detail,
}
impl Payload {
    fn expose(&mut self, row:&k::CeInspectEntry) {
        let field=|id:u32| {
            let span=self.cells[id.checked_sub(1)? as usize];
            if span.first==u32::MAX {return None}
            let start=span.first as usize;
            Some(std::str::from_utf8(&self.text[start..start+span.count as usize]).unwrap().into())
        };
        let b=&row.body;
        self.public=Detail {
            target:field(b.target), handler:field(b.handler), refusal:field(b.refusal),
            old:(0..row.writes).map(|i|field(b.old_values+i)).collect(),
        };
    }
}
impl History {
    fn position(&self,index:u64)->Option<usize>{
        k::ce_detail(&self.turns[..self.state.live as usize],index).unwrap().try_into().ok()
    }
    fn get(&self,index:u64)->Option<&Detail>{
        let row=&self.rows[self.position(index)?];
        Some(&self.grants[row.slot as usize-1].as_ref().unwrap().public)
    }
    fn forget(&mut self,before:u64) {
        let mut released=vec![0;self.state.live as usize];
        let count=k::ce_inspect_drop(&mut self.state,&mut self.turns,&mut self.rows,before,&mut released).unwrap();
        for &slot in &released[..count as usize] {self.grants[slot as usize-1]=None}
    }
    fn put(&mut self,index:u64,target:Option<String>,handler:Option<String>,refusal:Option<String>,writes:usize){
        let flags=target.is_some() as u32+2*handler.is_some() as u32+4*refusal.is_some() as u32;
        let (t,h,r)=(target.unwrap_or_default(),handler.unwrap_or_default(),refusal.unwrap_or_default());
        if self.rows.len()==self.state.live as usize {
            self.turns.push(0);
            self.rows.push(Default::default());
            self.grants.push(None);
        }
        let mut value=Payload{text:vec![0;t.len()+h.len()+r.len()],cells:vec![Default::default();writes+3],..Default::default()};
        let at=k::ce_inspect_assign(&mut self.state,&mut self.turns,&mut self.rows,index,flags,
            t.as_bytes(),h.as_bytes(),r.as_bytes(),writes.try_into().unwrap(),&mut value.text,&mut value.cells).unwrap();
        let row=&self.rows[usize::try_from(at).unwrap()];
        value.expose(row);
        self.grants[row.slot as usize-1]=Some(value);
    }
    fn patch(&mut self,index:u64,target:Option<String>,handler:Option<String>,writes:&[&str],old:&[(String,String)],secure:bool){
        let Some(at)=self.position(index) else {return};
        let row=&mut self.rows[at];
        let value=self.grants[row.slot as usize-1].as_mut().unwrap();
        let flags=target.is_some() as u32+2*handler.is_some() as u32;
        let (t,h)=(target.unwrap_or_default(),handler.unwrap_or_default());
        let (mut names,mut input)=(Vec::new(),Vec::new());
        let ends:Vec<_>=old.iter().map(|(name,_)|{
            names.extend_from_slice(name.as_bytes());
            names.len().try_into().unwrap()
        }).collect();
        let mut pack=|s:&str|{
            let first=input.len().try_into().unwrap();
            input.extend_from_slice(s.as_bytes());
            k::CeSpan{first,count:s.len().try_into().unwrap()}
        };
        let keys:Vec<_>=writes.iter().map(|s|pack(s)).collect();
        let values:Vec<_>=old.iter().map(|(_,s)|pack(s)).collect();
        let mut hits=vec![0;keys.len()];
        value.cells.resize(keys.len()+3,Default::default());
        loop {
            match k::ce_inspect_patch(row,&mut value.text,&mut value.cells,flags,t.as_bytes(),h.as_bytes(),
                cfg!(exact_native),secure,&names,&ends,&input,&keys,&values,&mut hits).unwrap() {
                0=>break,
                1=>value.text.resize((value.text.len()*2).max(64),0),
                _=>unreachable!(),
            }
        }
        value.expose(row);
    }
}
