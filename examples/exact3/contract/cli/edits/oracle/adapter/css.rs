use std::collections::{BTreeMap,BTreeSet};
pub(super) const MAX_SUBSTITUTION_BYTES:usize=16*1024*1024;
pub(super) struct Value {
    pub text:String,
    pub changed:bool,
    pub reads:BTreeSet<String>,
    first:u32,
    last:u32,
}
pub(super) type Scope<'a>=BTreeMap<&'a str,Value>;

pub(super) fn resolve(text:&str, scopes:&[Scope<'_>], declaration:bool, remaining:&mut usize) -> Result<Value,String> {
    let mut rows=vec![];
    let mut table=vec![];
    for scope in scopes {
        for (key,value) in scope {
            for s in [*key,&value.text] {
                rows.extend([u32::try_from(table.len()).unwrap(),u32::try_from(s.len()).unwrap()]);
                table.extend_from_slice(s.as_bytes());
            }
            rows.extend([value.first,value.last]);
        }
    }
    let mut meta=[0;6];
    let mut offsets=vec![0;text.len().min(1024)];
    let mut dst=vec![0;128];
    loop {
        let n=cli_k::css::cli_edits_resolve(text.as_bytes(),&table,&rows,declaration,
            (*remaining).try_into().unwrap(),&mut meta,&mut offsets,&mut dst).unwrap();
        if n == -1 {
            let size=(dst.len()*2).min(u32::MAX as usize);
            assert!(size>dst.len());
            dst.resize(size,0);
            offsets.resize(text.len(),0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        let output=String::from_utf8(dst).unwrap();
        *remaining=meta[1] as usize;
        if meta[0]==1 { return Err(output); }
        let mut reads=BTreeSet::new();
        for pair in offsets[..meta[5] as usize*2].chunks_exact(2) {
            let name=&text.as_bytes()[pair[0] as usize..pair[1] as usize];
            let mut bytes=vec![0;name.len()*3];
            let end=cli_k::css_tokens::cli_css_decode(name,&mut bytes).unwrap();
            bytes.truncate(usize::try_from(end).unwrap());
            reads.insert(String::from_utf8(bytes).unwrap());
        }
        return Ok(Value{text:output,changed:meta[2]==1,reads,first:meta[3],last:meta[4]});
    }
}
