use super::*;
use crate::params::{ComponentParam,ParamAttr,ParamValue};
use crate::migrate::Edit;
use crate::cst::SyntaxKind;
const NONE:u32=u32::MAX;

struct Rows {
    base:usize,
    a:Vec<u32>,
    root:u32,
    text:String,
    tokens:Vec<u32>,
    expr:Vec<Expr>,
    args:Vec<Vec<Expr>>,
    targets:Vec<String>,
    stmts:Vec<Stmt>,
}

impl Rows {
    fn new(p:&Parser, max:usize)->Self {
        let mut tokens=Vec::new();
        let mut text=String::new();
        let mut lines=None;
        for t in p.tokens.iter().skip(p.pos).take(max) {
            let at=t.span;
            let (kind,word,n,unit)=match &t.kind {
                TokenKind::Ident(s)=>(0,s.as_str(),0,0),
                TokenKind::Number(n)=>{
                    let src=lines.get_or_insert_with(||p.source.lines().collect::<Vec<_>>());
                    let s=src.get((at.line-1) as usize).and_then(|line|line.get((at.col-1) as usize..(at.end_col-1) as usize)).unwrap_or("");
                    (1,s,n.to_bits(),0)
                },
                TokenKind::Unit(n,u)=>(2,"",n.to_bits(),crate::grammar_table::KNOWN_UNITS.iter().position(|v|v==u).unwrap() as u32),
                TokenKind::Str(s)=>(3,s.as_str(),0,0),
                TokenKind::Template(s)=>(4,s.as_str(),0,0),
                TokenKind::Punct(s)=>(5,*s,0,0),
                TokenKind::Newline=>(6,"",0,0),
                TokenKind::Indent=>(7,"",0,0),
                TokenKind::Dedent=>(8,"",0,0),
                TokenKind::Eof=>(9,"",0,0),
            };
            let lo=text.len();
            text.push_str(word);
            tokens.extend([kind,at.line,at.col,at.end_col,at.source_id,t.raw_idx.unwrap_or(NONE),lo as u32,text.len() as u32,n as u32,(n>>32) as u32,unit]);
        }
        let count=tokens.len()/11;
        Self{base:p.pos,a:vec![0;512+count*12],root:NONE,tokens,text,expr:vec![],args:vec![],targets:vec![],stmts:vec![]}
    }
    fn word(&self,id:u32)->String{
        let i=id as usize*11;
        self.text[self.tokens[i+6] as usize..self.tokens[i+7] as usize].into()
    }
    fn span(&self,id:u32)->Span{
        let w=&self.tokens[id as usize*11..];
        Span::at(w[1],w[2],w[3],w[4])
    }
    fn row(&self,r:u32)->&[u32]{&self.a[r as usize+3..]}
    fn tag(&self,r:u32)->u32{self.a[r as usize+1]}
    fn list(&self,last:u32)->Vec<u32>{
        let mut result=vec![];
        if last!=NONE {
            let mut item=last;
            loop {
                item=self.a[item as usize+2];
                result.push(item);
                if item==last {break}
                assert!(result.len()<self.a.len());
            }
        }
        result
    }
    fn pair(&self,id:u32)->(String,Span){
        let t=self.row(id);
        (self.word(t[0]),self.span(t[1]))
    }
    fn ty(&self,id:u32)->TypeExpr{
        let x=self.row(id);
        let at=self.span(x[2]);
        match self.tag(id) {
            0=>TypeExpr::Enum(self.list(x[0]).iter().map(|&i|self.word(self.row(i)[0])).collect(),at),
            1=>TypeExpr::Id(self.word(x[0]),[IdCarrier::String,IdCarrier::Number][x[1] as usize],at),
            2=>TypeExpr::Named(if x[0]==NONE{"string".into()}else{self.word(x[0])},at),
            3=>TypeExpr::Option(Box::new(self.ty(x[0])),at),
            4=>TypeExpr::List(Box::new(self.ty(x[0])),at),
            5=>TypeExpr::BoundedList(Box::new(self.ty(x[0])),x[1].try_into().unwrap(),at),
            6=>TypeExpr::Action((x[1]!=NONE).then(||self.list(x[0]).iter().map(|&i|self.ty(i)).collect()),at),
            7=>TypeExpr::Infer(at),
            _=>unreachable!()
        }
    }
    fn number(&self,id:u32)->f64{
        let i=id as usize*11;
        f64::from_bits(self.tokens[i+8] as u64 | (self.tokens[i+9] as u64)<<32)
    }
    fn publish(&self,p:&mut Parser){
        for i in self.list(self.a[7]){
            let e=self.row(i);
            let start=self.span(e[0]);
            match self.tag(i) {
                3|4=>{
                    let open=self.span(e[0]+1);
                    let close=self.span(e[1]);
                    let retired=self.tag(i)==4;
                    if retired {
                        p.retired.push(SyntaxError{id:"syntax-list-type",message:format!("write `{}[]`: a list type is `T[]`, as in TypeScript", self.ty(e[2])),span:start});
                    }
                    let edits=if retired {Some(&mut p.edits)}else{p.canonical_option_edits.as_mut()};
                    if let Some(edits)=edits{
                        edits.extend([Edit::new(start,start,""), Edit::new(open,open,""), Edit::new(close,close,if retired{"[]"}else{"?"})]);
                    }
                }
                tag=>{
                    let at=p.pos;
                    p.pos=self.base+e[0] as usize;
                    let mark=p.mark();
                    p.pos=self.base+e[1] as usize;
                    p.finish(mark,match tag{1=>SyntaxKind::IndentBlock,2=>SyntaxKind::OptionalType,8=>SyntaxKind::SlashdashItem,9=>SyntaxKind::ComponentDecl,_=>unreachable!()});
                    p.pos=at;
                }
            }
        }
    }
    fn expression(&self,id:u32)->Expr {self.expr[id as usize].clone()}
    fn optional(&self,id:u32)->Option<Expr>{(id!=NONE).then(||self.expression(id))}
    fn parse(p:&mut Parser,op:u32,owner:Span)->R<Self>{
        let mut d=Self::new(p,usize::MAX);
        let mut dst=vec![0;1024+d.text.len()*3];
        let mut replies=vec![];
        loop {
            let r=syntax_ffi::cs_decl_parse(op,&d.tokens,d.text.as_bytes(),&replies,&mut d.a,&mut dst).unwrap();
            if r.status==3{d.a.resize(d.a.len()*2,0);continue}
            if r.status==6{dst.resize(dst.len()*2,0);continue}
            p.pos=d.base+d.a[1] as usize;
            if r.status==402 {
                let child=d.a[4];
                let value=match child {
                    1|4=>{
                        let v=if child==1{p.expr()?}else{p.parse_duration_expr()?};
                        d.expr.push(v);
                        d.expr.len()-1
                    }
                    2=>{d.args.push(p.call_args()?);d.args.len()-1}
                    3=>{d.targets.push(p.parse_source_target(owner)?);d.targets.len()-1}
                    5=>{d.stmts.push(p.stmt(owner)?);d.stmts.len()-1}
                    _=>panic!("child {child}")
                };
                replies.extend([child,r.value,(p.pos-d.base) as u32,value as u32]);
                continue
            }
            d.publish(p);
            if r.status!=0 {
                let raw=std::str::from_utf8(&dst[..d.a[3] as usize]).unwrap();
                let (id,message)=raw.split_once('|').unwrap_or_else(||panic!("status {} op {op} at {}",r.status,r.value));
                return Err(SyntaxError{id:static_id(id),message:message.into(),span:d.span(r.value)});
            }
            d.root=r.value;
            return Ok(d);
        }
    }
}
impl Parser<'_>{
    pub(super) fn type_expr(&mut self)->R<TypeExpr>{
        let d=Rows::parse(self,38,self.peek().span)?;
        Ok(d.ty(d.root))
    }
    pub(super) fn clause_ahead(&mut self,word:&str,continued:&mut bool)->bool{
        let d=Rows::new(self,3);
        let flags=syntax_ffi::cs_decl_clause(&d.tokens,d.text.as_bytes(),word.as_bytes(),*continued).unwrap();
        self.pos+=(flags&3) as usize;
        *continued=flags&4!=0;
        flags&8!=0
    }
    pub(super) fn params_section(&mut self)->R<Vec<ComponentParam>>{
        let d=Rows::parse(self,142,self.peek().span)?;
        Ok(d.list(d.row(d.root)[3]).into_iter().map(|id|{
            let x=d.row(id);
            let attrs=d.list(x[4]).into_iter().map(|i|{
                let a=d.row(i);
                let value=d.row(a[1])[0];
                ParamAttr{name:d.word(a[0]),value:match d.tag(a[1]){
                    0=>ParamValue::Str(d.word(value)),
                    1=>ParamValue::Number(d.number(value)),
                    _=>unreachable!()
                },span:d.span(a[2])}
            }).collect();
            ComponentParam{name:d.word(x[0]),kind:(x[1]..x[2]-1).map(|i|d.word(i)).collect(),default:d.word(x[2]),default_span:d.span(x[3]),attrs,span:d.span(x[5])}
        }).collect())
    }
    pub(super) fn mutation(&mut self)->R<MutationDecl>{
        let d=Rows::parse(self,46,self.peek().span)?;
        let x=d.row(d.root);
        self.names.names.insert(d.span(x[5]),d.span(x[0]));
        let then=(x[4]!=NONE).then(||{
            let t=d.row(x[4]);
            self.names.names.insert(d.span(t[1]),d.span(t[0]));
            d.pair(x[4])
        });
        Ok(MutationDecl{name:d.word(x[0]),shape:d.ty(x[1]),mode:[MutationMode::Newest,MutationMode::Queue,MutationMode::Parallel][x[2] as usize],refreshes:d.list(x[3]).iter().map(|&i|d.pair(i)).collect(),then,span:d.span(x[5])})
    }
    pub(super) fn source_decl(&mut self)->R<SourceDecl>{
        let d=Rows::parse(self,25,self.peek().span)?;
        let x=d.row(d.root);
        self.names.names.insert(d.span(x[5]),d.span(x[0]));
        let params=d.list(x[1]).into_iter().map(|id|{
            let v=d.row(id);
            Param{name:d.word(v[0]),ty:Some(d.ty(v[1])),span:d.span(v[2])}
        }).collect();
        let lines=d.list(x[4]).into_iter().map(|id|{
            let v=d.row(id);
            let words=d.list(v[1]).into_iter().map(|w|{
                let s=d.word(d.row(w)[0]);
                match d.tag(w){0=>SourceWord::Bare(s),1=>SourceWord::Quoted(s),2=>SourceWord::Number(s),_=>unreachable!()}
            }).collect();
            SourceLine{key:d.word(v[0]),words,span:d.span(v[2])}
        }).collect();
        Ok(SourceDecl{name:d.word(x[0]),params,profile:[SourceProfile::Shape,SourceProfile::RemoteX3rs][x[2] as usize],shape:d.ty(x[3]),lines,span:d.span(x[5])})
    }
}
