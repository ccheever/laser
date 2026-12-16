// Adapted from forma/oracle/adapter/syntax.rs, check/oracle/design.rs
// and transactions/oracle/{prepare.py,adapter/history.rs}. These copies
// lift the public types used by the CLI. The K providers own the decisions.
use exact_forma::{Design,Axis,Token,When,Dial,DialKind,At,Component,Param,Diagnostic,Vocab,Op};
use exact_forma::history::{What,Edit,Revert,Conflict};
use crate::fe_design as k;
struct Row<'a>(&'a [u8]);
impl Row<'_> {
    fn word(&mut self) -> u32 {
        let (word, rest) = self.0.split_at(4);
        self.0=rest;
        u32::from_le_bytes(word.try_into().unwrap())
    }
    fn optional(&mut self) -> Option<String> {
        let n=self.word();
        if n==u32::MAX { return None; }
        let (text, rest)=self.0.split_at(n as usize);
        self.0=rest;
        Some(std::str::from_utf8(text).unwrap().to_owned())
    }
    fn text(&mut self) -> String { self.optional().unwrap() }
    fn name(&mut self, line:u32, col:u32) -> At<String> {
        At{value:self.text(),line,col}
    }
    fn value(&mut self,line:u32) -> At<String> {
        let col=self.word();
        self.name(line,col)
    }
    fn range(&mut self) -> Option<(String,String)> {
        (self.word()!=0).then(|| (self.text(),self.text()))
    }
    fn pairs(&mut self) -> Vec<(String,String)> {
        let mut pairs=vec![];
        while !self.0.is_empty() { pairs.push((self.text(),self.text())); }
        pairs
    }
}

pub(crate) fn diagnostics(mut bytes: &[u8]) -> Vec<Diagnostic> {
    let mut errors=Vec::new();
    while !bytes.is_empty() {
        let n=Row(bytes).word() as usize;
        let mut r=Row(&bytes[4..n]);
        bytes=&bytes[n..];
        let id=match r.word() {
            100=>"forma-header",101=>"forma-indent",102=>"forma-block",
            103=>"forma-syntax",104=>"forma-component",105=>"forma-fmt",
            _=>unreachable!(),
        };
        errors.push(Diagnostic {id, line:r.word(), col:r.word(),
            message:std::str::from_utf8(r.0).unwrap().to_owned()});
    }
    errors
}

fn design(mut bytes: &[u8]) -> Design {
    let mut d=Design::default();
    let mut tokens=&mut d.tokens;
    while !bytes.is_empty() {
        let n=Row(bytes).word() as usize;
        let mut r=Row(&bytes[4..n]);
        bytes=&bytes[n..];
        let (tag,line,col)=(r.word(),r.word(),r.word());
        match tag {
            1=>d.name=r.text(),
            2=>{
                let name=r.name(line,col);
                let under_dark=r.word()!=0;
                let mut values=Vec::new();
                while !r.0.is_empty() { values.push(r.text()); }
                d.axes.push(Axis{name,values,under_dark});
            }
            3=>d.dials.push(Dial{name:r.name(line,col),
                kind:[DialKind::Color,DialKind::Length,DialKind::Number][r.word() as usize],
                value:r.value(line),range:r.range(),meta:r.pairs()}),
            4..=6=>{
                tokens=match tag {4=>&mut d.tokens,5=>&mut d.icons,_=>&mut d.params};
                tokens.push(Token{name:r.name(line,col),kind:r.optional(),
                    value:r.value(line),whens:vec![],meta:r.pairs()});
            }
            7=>d.exports=Some(Vec::new()),
            8=>d.components.push(Component{name:r.name(line,col),params:vec![]}),
            9=>d.components.last_mut().unwrap().params.push(Param{name:r.name(line,col),
                kind:r.text(),value:r.value(line),range:r.range(),meta:r.pairs()}),
            10=>d.exports.as_mut().unwrap().push(r.name(line,col)),
            11=>tokens.last_mut().unwrap().whens.push(When{value:r.value(line),conds:r.pairs(),line,col}),
            _=>unreachable!(),
        }
        assert!(r.0.is_empty());
    }
    d
}

/// Parse into the public Rust types using the K design stream.
pub fn parse(src: &str) -> Result<Design, Vec<Diagnostic>> {
    let s=src.as_bytes();
    let rows=k::forma_lines(s,&mut []).unwrap() as usize;
    let mut lines=vec![0;6*rows];
    let mut words=vec![0;s.len()+1];
    let mut tmp=vec![0;s.len().max(48)];
    let mut output=vec![0; s.len()+rows*40+128];
    loop {
        let code=k::forma_parse(s,&mut lines,&mut words,&mut tmp,&mut output).unwrap();
        let bytes=&output[..code as u32 as usize];
        match code>>32 {
            0=>return Ok(design(bytes)),
            1=>return Err(diagnostics(bytes)),
            2=>output.resize(output.len().saturating_mul(2).min(u32::MAX as usize),0),
            _=>unreachable!(),
        }
    }
}

struct Tape(Vec<u8>);
impl Tape {
    fn here(&self)->usize {self.0.len()}
    fn reserve(&mut self,n:usize)->usize {
        let i=self.here();self.0.resize(i+4*n,0);i
    }
    fn word(&mut self,i:usize,v:u32){self.0[i..i+4].copy_from_slice(&v.to_le_bytes())}
    fn link(&mut self,i:usize){self.word(i,self.here().try_into().unwrap())}
    fn obj(&mut self,i:usize,n:usize)->usize{self.link(i);self.reserve(n)}
    fn text(&mut self,i:usize,v:&str){
        let at=self.obj(i,1);
        self.word(at,v.len().try_into().unwrap());
        self.0.extend(v.as_bytes())
    }
    fn at(&mut self,i:usize,v:&At<String>){
        self.text(i,&v.value);self.word(i+4,v.line);self.word(i+8,v.col)
    }
    fn list<T>(&mut self,i:usize,v:&[T],f:impl Fn(&mut Self,usize,&T)){
        let at=self.obj(i,1+v.len());
        self.word(at,v.len().try_into().unwrap());
        for (j,item) in v.iter().enumerate(){f(self,at+4+j*4,item)}
    }
    fn strings(&mut self,i:usize,v:&[String]){self.list(i,v,|s,p,w|s.text(p,w))}
    fn pair(&mut self,i:usize,v:&(String,String)){
        let at=self.obj(i,2);self.text(at,&v.0);self.text(at+4,&v.1)
    }
    fn token(&mut self,i:usize,t:&Token){
        let a=self.obj(i,9);
        self.at(a,&t.name);self.at(a+12,&t.value);
        if let Some(k)=&t.kind{self.text(a+24,k)}
        self.list(a+28,&t.whens,|s,p,w|{
            let a=s.obj(p,6);s.at(a,&w.value);s.word(a+12,w.line);s.word(a+16,w.col);
            s.list(a+20,&w.conds,Self::pair)
        });
        self.list(a+32,&t.meta,Self::pair)
    }
}

fn append(s:&mut Tape,base:usize,d:&Design,v:&Vocab){
    s.text(base,&d.name);
    s.list(base+4,&d.axes,|s,p,x|{
        let a=s.obj(p,5);s.at(a,&x.name);s.word(a+12,x.under_dark as u32);s.strings(a+16,&x.values)
    });
    s.list(base+8,&d.dials,|s,p,x|{
        let a=s.obj(p,9);s.at(a,&x.name);s.at(a+12,&x.value);s.word(a+24,x.kind as u32);
        if let Some(pair)=&x.range{s.pair(a+28,pair)}
        s.list(a+32,&x.meta,Tape::pair)
    });
    s.list(base+12,&d.tokens,Tape::token);s.list(base+16,&d.icons,Tape::token);s.list(base+20,&d.params,Tape::token);
    s.list(base+24,&d.components,|s,p,c|{
        let a=s.obj(p,4);s.at(a,&c.name);
        s.list(a+12,&c.params,|s,p,x|{
            let a=s.obj(p,9);s.at(a,&x.name);s.at(a+12,&x.value);s.text(a+24,&x.kind);
            if let Some(pair)=&x.range{s.pair(a+28,pair)}
            s.list(a+32,&x.meta,Tape::pair)
        })
    });
    if let Some(rows)=&d.exports{s.list(base+28,rows,|s,p,e|{let a=s.obj(p,3);s.at(a,e)})}
    s.list(base+32,&v.roles,|s,p,r|{
        let a=s.obj(p,5);s.text(a,&r.name);s.word(a+4,r.system as u32);
        s.text(a+8,&r.fallback[0]);s.text(a+12,&r.fallback[1]);s.word(a+16,r.accent as u32)
    });
    s.strings(base+36,&v.named_lengths);s.list(base+40,&v.sizes,Tape::pair);s.strings(base+44,&v.bases);

}
fn versions(a:&Design,b:&Design,c:&Design)->Vec<u8>{
    let mut s=Tape(vec![0;144]);
    for (i,d) in [a,b,c].iter().enumerate(){append(&mut s,i*48,d,&Vocab::default())}
    s.0
}
fn loan(f:impl Fn(&mut [u8])->u32)->Vec<u8>{
    let mut dst=vec![0;256];
    loop{
        let n=f(&mut dst);
        if n!=u32::MAX{dst.truncate(n as usize);return dst}
        dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);
    }
}
fn events(a:&Design,b:&Design,c:Option<&Design>)->Vec<u8>{
    let s=versions(a,b,c.unwrap_or(&Design::default()));
    let mut work=vec![0;s.len()/2+64];
    let mut text=vec![0;256];let mut aux=text.clone();
    let mut dst=vec![0;s.len()+256];
    loop{
        let n=k::forma_history_edits(&s,c.is_some(),&mut work,&mut text,&mut aux,&mut dst).unwrap();
        if n!=u32::MAX{
            dst.truncate(n as usize);
            if c.is_none(){return dst}
            return loan(|out|k::forma_history_order(&dst,out).unwrap())
        }
        work.resize(work.len().saturating_mul(2).min(u32::MAX as usize),0);
        text.resize(text.len().saturating_mul(2).min(u32::MAX as usize),0);aux.resize(text.len(),0);
        dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0)
    }
}
fn optional(v:&mut Row)->Option<String>{
    if v.0.starts_with(&u32::MAX.to_le_bytes()){v.word();None}else{Some(v.text())}
}
fn pairs(v:&mut Row)->Vec<(String,String)>{(0..v.word()).map(|_|(v.text(),v.text())).collect()}
fn strings(v:&mut Row)->Vec<String>{(0..v.word()).map(|_|v.text()).collect()}
fn record(v:&mut Row)->Edit{
    Edit{what:[What::Token,What::Param,What::Dial,What::Axis,What::Other][v.word() as usize],
        name:v.text(),when:pairs(v),before:optional(v),after:optional(v)}
}
fn operation(tag:u32,v:&mut Row)->Op{
    let name=v.text();
    match tag{
        10=>Op::AddAxis{name,under_dark:v.word()!=0,values:strings(v)},
        11=>Op::AddAxisValue{axis:name,value:v.text(),before:optional(v)},
        12=>Op::AddToken{name,kind:optional(v),value:v.text(),meta:strings(v),
            whens:(0..v.word()).map(|_|(pairs(v),v.text(),None)).collect(),comment:None,before:optional(v)},
        20=>Op::SetDial{name,value:v.text()},
        21=>Op::SetToken{name,when:pairs(v),value:v.text(),at:None,comment:None},
        22=>Op::UnsetTokenWhen{name,when:pairs(v)},
        23=>Op::SetParam{name,when:pairs(v),value:v.text(),respell:None},
        24=>Op::UnsetParam{name,when:pairs(v),respell:None},
        30=>Op::RemoveToken{name},
        31=>Op::RemoveAxisValue{axis:name,value:v.text()},
        _=>unreachable!()
    }
}
/// Read a change as edits.
pub fn edits(old:Option<&Design>,new:Option<&Design>)->Result<Vec<Edit>,String>{
    let empty=Design::default();
    let raw=events(old.unwrap_or(&empty),new.unwrap_or(&empty),None);
    let mut v=Row(&raw);
    if v.word()==0{return Err(String::from_utf8(v.0.to_vec()).unwrap())}
    let mut result=vec![];
    while !v.0.is_empty(){v.word();assert_eq!(v.word(),1);result.push(record(&mut v))}
    Ok(result)
}
/// Inverse against the current design.
pub fn revert(old:&Design,new:&Design,now:&Design)->Revert{
    let raw=events(old,new,Some(now));
    let mut v=Row(&raw);
    assert_eq!(v.word(),1);
    let mut result=Revert::default();
    while !v.0.is_empty(){
        v.word();
        match v.word(){
            2=>result.already.push(record(&mut v)),
            3=>result.conflicts.push(Conflict{edit:record(&mut v),now:optional(&mut v),why:v.text()}),
            tag=>result.ops.push(operation(tag,&mut v))
        }
    }
    result
}
