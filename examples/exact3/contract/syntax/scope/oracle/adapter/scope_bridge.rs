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
        // Unit keys are opaque Rust indices. Use one injective mapping per
        // loan so that equality in K also covers keys above u32::MAX.
        let mut ids=HashMap::new();
        let mut handle=|key:usize|{
            let next=u32::try_from(ids.len()).expect("too many distinct unit handles");
            *ids.entry(key).or_insert(next)
        };
        let unit=handle(s.unit);
        let mut words=vec![];
        let mut other=HashMap::new();
        let mut foreign=HashMap::new();
        for ((kind,name),to) in &s.names{
            words.extend([*kind as u32,self.word(name),self.word(to),0]);
        }
        for ((kind,name),row) in s.elsewhere.iter(){
            other.insert((words.len()/4).try_into().unwrap(),row);
            words.extend([7+*kind as u32,self.word(name),self.word(&row.declared),handle(row.unit)]);
        }
        for (name,owners) in s.foreign_shapes.iter(){
            for (unit,file) in owners{
                foreign.insert((words.len()/4).try_into().unwrap(),file.as_str());
                words.extend([14,self.word(name),self.word(file),handle(*unit)]);
            }
        }
        for (ns,set) in [(15,&s.builtin_types),(16,&s.shapes),(17,&s.modules),(18,&s.data_bindings)] {
            for name in set.iter(){
                let id=self.word(name);
                words.extend([ns,id,id,0]);
            }
        }
        Table{unit,words,other,foreign}
    }
}
pub(crate) fn elsewhere<'a>(s:&'a Scope,kind:Kind,name:&str)->Option<&'a Elsewhere>{
    let mut d=Store::default();
    let t=d.scope(s);
    let key=d.word(name);
    let i=scope_ffi::cs_scope_elsewhere(kind as u32,key,t.unit,&t.words,&d.ranges,&d.bytes).unwrap();
    t.other.get(&i).copied()
}
pub(crate) fn foreign_shape<'a>(s:&'a Scope,name:&str)->Option<&'a str>{
    let mut d=Store::default();
    let t=d.scope(s);
    let key=d.word(name);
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
        if status==NIL {extra*=2;continue;}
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
