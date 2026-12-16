use crate::LowerError;
mod tree;
mod counts;
pub(super) use tree::Tree;
const IDS:&[&str]=&[
    "", "lower-state-dead", "lower-svg-use-foreign-object",
    "lower-round-button-label", "lower-empty-state-in-list", "lower-summary-card-in-list",
    "lower-control-image-unnamed", "lower-control-unnamed", "lower-press-not-control",
    "lower-role-keys","lower-nested-button","lower-dialog-role","lower-level-without-heading",
    "lower-swipe-wiring","lower-navigation-key","lower-navigation-split","lower-image-source",
    "lower-sound-undeclared","lower-count-plural"
];
impl Tree {
    pub fn view(nodes:&[contract_syntax::Node])->Self {
        let mut t=Self::new();
        t.nodes(nodes);
        t
    }
    pub fn file(checked:&contract_types::Checked<'_>)->Self {
        let mut t=Self::new();
        t.components(checked);
        t
    }
}
// HARVEST
pub(super) fn save(op:u32, data:&[u8], expected:&[u8]){
    use std::io::Write;
    let path=std::env::var("WC_HARVEST").unwrap();
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    let hex=|b:&[u8]| b.iter().map(|x|format!("{x:02x}")).collect::<String>();
    f.write_all(format!("{op}\t{}\t{}\n",hex(data),hex(expected)).as_bytes()).unwrap();
}
pub(super) fn capture(mut t:Tree,op:u32,out:&[LowerError]){
    t.end();
    let mut bytes=vec![];
    for e in out {
        let code=u32::try_from(IDS.iter().position(|&s|s==e.id).unwrap()).unwrap();
        bytes.extend(u32::try_from(bytes.len()+12+e.message.len()).unwrap().to_le_bytes());
        bytes.extend(t.coordinates[&e.span].to_le_bytes());
        bytes.extend(code.to_le_bytes());
        bytes.extend(e.message.as_bytes());
    }
    save(op,&t.data,&bytes);
}
// ADAPTER
pub(super) use wc_ffi as api;
pub(super) fn invoke(op:u32,data:&[u8])->Vec<u8>{
    let mut out=vec![0;512];
    loop {
        let n=api::cl_warnings_content(op,data,&mut out).unwrap();
        if n==u32::MAX-1 {
            out.resize(out.len().checked_mul(2).unwrap(),0);
            continue;
        }
        assert!((n as usize)<=out.len(),"invalid warning projection {op}");
        out.truncate(n as usize);
        return out;
    }
}
pub(super) fn evaluate(mut t:Tree,op:u32)->Vec<LowerError>{
    t.end();
    let out=invoke(op,&t.data);
    let word=|a:&[u8],p:usize|u32::from_le_bytes(a[p..p+4].try_into().unwrap()) as usize;
    let mut i=0;
    let mut errors=vec![];
    while i<out.len(){
        let stop=word(&out,i);
        let row=word(&out,i+4);
        errors.push(LowerError{
            span:t.sites[word(&t.data,row+if op==21{8}else{16})],
            id:IDS[word(&out,i+8)],
            message:String::from_utf8(out[i+12..stop].to_vec()).unwrap(),
        });
        i=stop;
    }
    errors
}
pub(super) fn applied(s:&str)->u64 {api::cl_warnings_applied(s.as_bytes()).unwrap()}
#[cfg(test)]
pub(super) fn fits(pattern:&[u8],path:&str)->bool {api::cl_warnings_sound_fits(pattern,path.as_bytes()).unwrap()}
