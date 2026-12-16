// The layout is produced by K. These conversions restore the Rust public
// data types and the static diagnostic identifiers required by callers.
use crate::component::{Component, Param};
use laser_forma as k;

impl DialKind {
    /// The spelling supplied by the grammar.
    pub fn name(self) -> &'static str {
        static NAMES: std::sync::OnceLock<[String;3]> = std::sync::OnceLock::new();
        &NAMES.get_or_init(|| std::array::from_fn(|i| {
            let mut dst = [0; 8];
            let n=k::forma_dial_kind_name(i as u32, &mut dst).unwrap();
            String::from_utf8(dst[..n as usize].to_vec()).unwrap()
        }))[self as usize]
    }
}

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
            2=>output.resize(output.len().checked_mul(2).unwrap(),0),
            _=>unreachable!(),
        }
    }
}
