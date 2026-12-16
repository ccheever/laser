use crate::scope::{Kind,Scope,Missing,Elsewhere};
const KINDS:[Kind;7]=[Kind::Component,Kind::Call,Kind::Style,Kind::Decoration,Kind::Atom,Kind::Keyframes,Kind::Timeline];
struct Table<'a>{
    unit:u32,
    words:Vec<u32>,
    other:HashMap<u32,&'a Elsewhere>,
    foreign:HashMap<u32,&'a str>,
}
impl Store {
    fn scope<'a>(&mut self,s:&'a Scope)->Table<'a>{
        // A projected row with an owner has already passed K's full-width
        // foreign-unit check. The document only needs the two equality classes.
        let unit=0;
        let original=self.bytes.len();
        let base=self.ranges.len();
        let page=|d:&Self,name:&str,size:usize,owners:&[u64],sets:bool|{
            let filter=d.bytes.len().saturating_sub(original).saturating_add(size)>1<<20
                || d.ranges.len()-base>=65536;
            let text=if sets {&d.bytes[..]} else {&d.bytes[..original]};
            scope_ffi::cs_scope_page(s.unit as u64,owners,filter,name.as_bytes(),text).unwrap()
        };
        let mut words=vec![];
        let mut other=HashMap::new();
        let mut foreign=HashMap::new();
        for ((kind,name),to) in &s.names{
            if page(self,name,name.len()+to.len(),&[],false)==NIL {continue;}
            words.extend([*kind as u32,self.word(name),self.word(to),0]);
        }
        for ((kind,name),row) in s.elsewhere.iter(){
            if page(self,name,name.len()+row.declared.len(),&[row.unit as u64],false)==NIL {continue;}
            other.insert((words.len()/4).try_into().unwrap(),row);
            words.extend([7+*kind as u32,self.word(name),self.word(&row.declared),1]);
        }
        for (name,owners) in s.foreign_shapes.iter(){
            for part in owners.rchunks(1024){
                let ids:Vec<_>=part.iter().map(|(owner,_)|*owner as u64).collect();
                let i=page(self,name,name.len(),&ids,false);
                if i==NIL {continue;}
                let file=&part[i as usize].1;
                foreign.insert((words.len()/4).try_into().unwrap(),file.as_str());
                words.extend([14,self.word(name),self.word(file),1]);
                break;
            }
        }
        for (ns,set) in [(15,&s.builtin_types),(16,&s.shapes),(17,&s.modules),(18,&s.data_bindings)] {
            for name in set.iter(){
                if page(self,name,name.len(),&[],true)==NIL {continue;}
                let id=self.word(name);
                words.extend([ns,id,id,0]);
            }
        }
        Table{unit,words,other,foreign}
    }
}
pub(crate) fn elsewhere<'a>(s:&'a Scope,kind:Kind,name:&str)->Option<&'a Elsewhere>{
    let mut d=Store::default();
    let key=d.word(name);
    let t=d.scope(s);
    let i=scope_ffi::cs_scope_elsewhere(kind as u32,key,t.unit,&t.words,&d.ranges,&d.bytes).unwrap();
    t.other.get(&i).copied()
}
pub(crate) fn foreign_shape<'a>(s:&'a Scope,name:&str)->Option<&'a str>{
    let mut d=Store::default();
    let key=d.word(name);
    let t=d.scope(s);
    let i=scope_ffi::cs_scope_foreign_shape(key,t.unit,&t.words,&d.ranges,&d.bytes).unwrap();
    t.foreign.get(&i).copied()
}
pub(crate) fn rewrite(file:&mut File,s:&Scope)->Result<(),SyntaxError>{
    let mut replies=vec![];
    let mut extra=512;
    loop{
        let mut d=Store::default();
        let id=file.pack(&mut d);
        let t=d.scope(s);
        let mut meta=d.reserve(t.unit,extra);
        let mut log=vec![0;extra];
        let status=scope_ffi::cs_rescope(id,&t.words,s.roster.is_some(),&replies,&mut d.rows,&mut d.cells,&mut d.ranges,&mut d.edges,&mut d.bytes,&mut meta,&mut log).unwrap();
        if status==NIL {extra=grow(extra);continue;}
        if status==4{
            replies.push(s.roster.unwrap()(d.text(meta[3])) as u8);
            continue;
        }
        file.apply(&d,id);
        for row in log[..4*meta[3] as usize].chunks_exact(4){
            match row[0]{
                6=>s.missing.borrow_mut().push(Missing{kind:KINDS[row[1] as usize],name:d.string(row[2]),span:d.spans[&row[3]]}),
                12=>s.refused.borrow_mut().push(d.error(row)),
                13=>return Err(d.error(row)),
                _=>unreachable!()
            }
        }
        assert_eq!(status,0);
        return Ok(());
    }
}
