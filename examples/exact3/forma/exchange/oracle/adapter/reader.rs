use crate::{k,View};

fn stripped(css:&str)->(Vec<u8>,Vec<u32>){
    let mut text=vec![0;css.len()];
    let mut lines=vec![0;css.len()+1];
    let n=k::forma_strip_comments(css.as_bytes(),&mut text,&mut lines).unwrap() as usize;
    assert!(n<=text.len());
    text.truncate(n);lines.truncate(n+1);
    (text,lines)
}
pub(crate) fn strip_comments(css:&str)->String{String::from_utf8(stripped(css).0).unwrap()}
/// Read the declaration blocks in source order.
pub fn css_blocks(css:&str)->Vec<Block>{css_read(css).0}
/// Return the blocks and their depth reports.
pub fn css_read(css:&str)->(Vec<Block>,Vec<Deep>){
    let (s,lines)=stripped(css);
    let mut marks=vec![0;s.len()];
    let mut decl=vec![0;s.len()+4];
    let mut deep=vec![0;2*s.len()+4];
    let mut bytes=vec![0;2*s.len()+64];
    let n=loop{
        let n=k::forma_css_read(&s,&lines,&mut marks,&mut decl,&mut deep,&mut bytes).unwrap();
        if n!=u32::MAX{break n as usize}
        bytes.resize(bytes.len()*2,0);
        if deep.len()<4*s.len()+4{deep.resize(deep.len()*2,0)}
    };
    let mut v=View(&bytes[..n]);
    let mut result=(Vec::new(),Vec::new());
    while !v.0.is_empty(){
        match v.word(){
            1=>result.0.push(Block{context:(0..v.word()).map(|_|v.text()).collect(),decls:(0..v.word()).map(|_|(v.text(),v.text())).collect()}),
            2=>{
                let line=v.word() as usize;let prelude=v.text();let label=v.borrow();
                let why=["nested past 64 rules","its prelude past 4 KiB","a custom property's value past 4 KiB",
                    "a custom property's value nested past 32 functions","a custom property's name past 256 bytes",
                    "its enclosing rules copy past 8 MiB"].into_iter().find(|s|*s==label).unwrap();
                result.1.push(Deep{prelude,line,why})
            }
            _=>unreachable!()
        }
    }
    result
}

/// Assign a dotted token name.
pub fn forma_name(prefix:&str,segments:&[&str])->String{
    let mut s=Vec::new();let mut ends=Vec::new();
    for x in std::iter::once(prefix).chain(segments.iter().copied()){
        s.extend(x.as_bytes());ends.push(s.len() as u32)
    }
    crate::text(|dst|k::forma_import_name(&s,&ends,dst).unwrap())
}
pub(crate) fn squash(v:&str)->String{crate::text(|dst|k::forma_import_squash(v.as_bytes(),false,dst).unwrap())}
/// Probe a literal against the design checker. K owns both the query
/// and the long-lived per-thread index. The thread lends storage.
pub fn unfolded(value:&str)->Option<String>{
    thread_local!{
        static SEEN:std::cell::RefCell<(Vec<u8>,Vec<u32>)>=std::cell::RefCell::new((vec![],vec![0;97]));
    }
    SEEN.with(|cell|{
        let (pool,tab)=&mut *cell.borrow_mut();
        loop{
            let mut op=0;
            let raw=crate::loan(|dst|loop{
                let n=k::forma_import_unfolded(op,value.as_bytes(),pool,&[],tab,dst).unwrap();
                if n==u32::MAX-1{tab.resize(tab.len()*2,0);op=4;continue}
                if op==4{op=0;continue}
                break n
            });
            let mut v=View(&raw);
            match v.word(){
                0=>{
                    let answer=crate::check(std::str::from_utf8(v.0).unwrap(),&crate::Vocab::default());
                    let (op,msg)=match &answer{
                        Ok(_)=>(1,""),Err(ds)=>ds.first().map_or((3,""),|d|(2,d.message.as_str()))
                    };
                    let row=crate::loan(|dst|k::forma_import_unfolded(op,value.as_bytes(),pool,msg.as_bytes(),tab,dst).unwrap());
                    pool.extend(row)
                }
                1=>return None,
                2=>return Some(v.text()),
                _=>unreachable!()
            }
        }
    })
}
/// Ask the checker to fold each candidate K supplies.
pub fn colour_literal(value:&str)->Option<String>{
    let mut tmp=vec![0;value.len()];
    let mut input=value.to_string();
    let mut state=0;
    let mut ok=false;
    loop{
        let raw=crate::loan(|dst|k::forma_import_colour_literal(state,input.as_bytes(),ok,&mut tmp,dst).unwrap());
        if raw.is_empty(){return None}
        let mut v=View(&raw);
        state=v.word();
        if state==3{return Some(input)}
        input=String::from_utf8(v.0.to_vec()).unwrap();
        ok=unfolded(&input).is_none();
    }
}

fn diagnostic(v:&mut View)->Diagnostic{
    let line=v.word();let col=v.word();let id=v.borrow();
    let key=["forma-import-count","forma-value-depth","forma-value-size","forma-import","forma-import-axis"]
        .into_iter().find(|x|*x==id).unwrap_or_else(||panic!("unknown import diagnostic {id}"));
    Diagnostic::new(key,v.text(),line,col)
}
/// Check value accounting.
pub fn counted(source:usize,mapped:usize,reported:usize)->Result<Counted,Vec<Diagnostic>>{
    let b=crate::loan(|dst|k::forma_import_counted(source as u64,mapped as u64,reported as u64,dst).unwrap());
    if b.is_empty(){Ok(Counted{source,mapped,reported})}else{Err(vec![diagnostic(&mut View(&b))])}
}
fn bound(mode:u32,tag:u32,line:u32,name:&str,value:&str)->Result<(),Vec<Diagnostic>>{
    let b=crate::loan(|dst|k::forma_import_bound(mode,tag,line,name.as_bytes(),value.as_bytes(),dst).unwrap());
    if b.is_empty(){Ok(())}else{Err(vec![diagnostic(&mut View(&b))])}
}
pub(crate) fn source_bound<'a>(values:impl IntoIterator<Item=(&'a str,&'a str)>)->Result<(),Vec<Diagnostic>>{
    for (n,v) in values{bound(0,0,1,n,v)?}
    Ok(())
}
pub(crate) fn source_read(blocks:&[Block],deep:&[Deep])->Result<(),Vec<Diagnostic>>{
    for d in deep{bound(1,0,d.line as u32,&d.prelude,d.why)?}
    for b in blocks{for (n,v) in &b.decls{bound(0,0,1,n,v)?}}
    Ok(())
}
pub(crate) fn bounded(import:Result<Import,Vec<Diagnostic>>)->Result<Import,Vec<Diagnostic>>{
    let imp=import?;
    for op in imp.ops.iter().chain(imp.offers.iter().flat_map(|o|&o.ops)){
        match op{
            Op::SetToken{name,value,..}=>bound(3,0,1,name,value)?,
            Op::SetDial{name,value}=>bound(3,1,1,name,value)?,
            Op::SetParam{name,value,..}=>bound(3,2,1,name,value)?,
            Op::AddToken{name,value,whens,..}=>{
                bound(3,3,1,name,value)?;
                for (_,v,_) in whens{bound(3,3,1,name,v)?}
            }
            _=>bound(3,4,1,"","")?
        }
    }
    Ok(imp)
}
