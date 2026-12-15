use contract_syntax::{SourceDecl, SourceWord, Span, Stmt};

#[derive(Default)]
pub(crate) struct Pack {
    pub data: Vec<u8>,
    pub rows: Vec<u32>,
    pub spans: Vec<Span>,
}
impl Pack {
    pub fn text(&mut self, s:&str) -> [u32;2] {
        let start = u32::try_from(self.data.len()).unwrap();
        self.data.extend_from_slice(s.as_bytes());
        [start,u32::try_from(s.len()).unwrap()]
    }
    pub fn lines(&mut self, decl:&SourceDecl) {
        for line in &decl.lines {
            let [at,n]=self.text(&line.key);
            self.rows.extend([at,n,line.span.line,line.words.len() as u32]);
            for i in 0..4 {
                let (kind,value)=match line.words.get(i) {
                    None=>(0,""),
                    Some(SourceWord::Bare(v))=>(0,v.as_str()),
                    Some(SourceWord::Quoted(v))=>(1,v.as_str()),
                    Some(SourceWord::Number(v))=>(2,v.as_str()),
                };
                let [a,b]=self.text(value);
                self.rows.extend([kind,a,b]);
            }
        }
    }
    pub fn statements(&mut self, body:&[Stmt]) {
        for s in body {
            let (kind,source,target,span)=match s {
                Stmt::Command{name,span,..}=>(2,name.as_str(),"",span),
                Stmt::Send{source,target,span,..}=>(1,source.as_str(),target.as_str(),span),
                Stmt::Call{action,span,..}=>(3,"",action.as_str(),span),
                Stmt::If{then,otherwise,..}=>{self.statements(then);self.statements(otherwise);continue}
                Stmt::Match{some,none,..}=>{self.statements(&some.1);self.statements(none);continue}
                Stmt::MatchArms{arms,..}=>{for a in arms {self.statements(&a.body)} continue}
                _=>continue,
            };
            let [a,b]=self.text(source);
            let [c,d]=self.text(target);
            self.spans.push(*span);
            self.rows.extend([kind,a,b,c,d]);
            if let Stmt::Call{body,..}=s { self.statements(body); }
        }
    }
}
