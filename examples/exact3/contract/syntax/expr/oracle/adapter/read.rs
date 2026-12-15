use super::*;
use crate::migrate::Edit;
use std::num::NonZeroU32;

#[derive(Default)]
struct Store {
    rows:Vec<u32>,cells:Vec<u64>,ranges:Vec<u32>,edges:Vec<u32>,bytes:Vec<u8>
}
impl Store {
    fn range(&self,id:u64)->std::ops::Range<usize>{
        let i=id as usize*2;
        self.ranges[i] as usize..self.ranges[i+1] as usize
    }
    fn row(&self,id:u64,kind:u32)->(u32,&[u64]){
        let i=id as usize*4;
        assert_eq!(self.rows[i],kind);
        (self.rows[i+1],&self.cells[self.rows[i+2] as usize..self.rows[i+3] as usize])
    }
}
trait Read:Sized {fn read(d:&Store,id:u64)->Self;}
impl Read for String {
    fn read(d:&Store,id:u64)->Self {String::from_utf8(d.bytes[d.range(id)].to_vec()).unwrap()}
}
impl<T:Read> Read for Box<T> {
    fn read(d:&Store,id:u64)->Self {Box::new(T::read(d,id))}
}
impl<T:Read> Read for Option<T>{
    fn read(d:&Store,id:u64)->Self {(id!=u32::MAX as u64).then(||T::read(d,id))}
}
impl<T:Read> Read for Vec<T>{
    fn read(d:&Store,id:u64)->Self {d.edges[d.range(id)].iter().map(|&x|T::read(d,x.into())).collect()}
}
impl Read for (String,Span){
    fn read(d:&Store,id:u64)->Self {let a=d.row(id,172).1;(String::read(d,a[0]),Span::read(d,a[1]))}
}
impl Read for Span {
    fn read(d:&Store,id:u64)->Self {
        let a=d.row(id,2).1;
        Span{line:u32::try_from(a[0]).expect("syntax index limit"),col:u32::try_from(a[1]).expect("syntax index limit"),end_col:u32::try_from(a[2]).expect("syntax index limit"),source_id:u32::try_from(a[3]).expect("syntax index limit"),expression:NonZeroU32::new(u32::try_from(a[4]).expect("syntax index limit"))}
    }
}
impl Read for bool {fn read(_:&Store,id:u64)->Self{id!=0}}
impl Read for u32 {fn read(_:&Store,id:u64)->Self{id.try_into().unwrap()}}
impl Read for NonZeroU32 {fn read(_:&Store,id:u64)->Self{Self::new(id.try_into().unwrap()).unwrap()}}
impl Read for f64 {fn read(_:&Store,id:u64)->Self{Self::from_bits(id)}}
include!("decode.rs");

pub(super) struct Stream(Vec<u32>,Vec<u8>);
impl Stream {
    fn new(ts:&[Token])->Self{
        let (mut words,mut text)=super::pack::pack(ts);
        let width=ts.iter().map(|t|if let TokenKind::Template(s)=&t.kind{s.len()}else{0}).sum::<usize>();
        if ts.iter().any(|t|matches!(t.kind,TokenKind::Template(_))) {
            let count=u32::try_from(ts.len()).expect("syntax index limit");
            let bytes=u32::try_from(text.len()).expect("syntax index limit");
            let mut size=width.min(1024)*3+16;
            let max=(u32::MAX as usize/11-ts.len()).min((u32::MAX as usize).saturating_sub(bytes as usize+2048));
            size=size.min(max);
            let mut tmp=vec![0;width];
            let mut raw=vec![0;width*5];
            let mut stack=vec![0;width+1];
            loop {
                words.resize((ts.len()+size)*11,0);
                text.resize(bytes as usize+size+2048,0);
                let r=syntax_ffi::cs_ex_expand(count,bytes,&mut words,&mut text,&mut tmp,&mut raw,&mut stack).unwrap();
                if r.count!=0 {
                    words.truncate(r.count as usize*11);
                    text.truncate(r.bytes as usize);
                    break;
                }
                assert!(size<max,"syntax token limit");
                size=(size*2).min(max);
            }
        }
        Self(words,text)
    }
    fn token(&self,i:u32)->&[u32]{&self.0[i as usize*11..][..11]}
    fn span(&self,i:u32)->Span{let a=self.token(i);Span::at(a[1],a[2],a[3],a[4])}
    fn word(&self,i:u32)->String{let a=self.token(i);String::from_utf8(self.1[a[6] as usize..a[7] as usize].to_vec()).unwrap()}
}
impl Parser<'_>{
    pub(super) fn look(&self,which:u32)->bool{
        let stream=self.stream.get_or_init(||Stream::new(&self.tokens));
        syntax_ffi::cs_ex_look(which,u32::try_from(self.pos).expect("syntax index limit"),&stream.0[..self.tokens.len()*11],&stream.1).unwrap()
    }
    pub(super) fn via_k<T:Read>(&mut self,mode:u32,anchor:usize)->R<T>{
        let stream=self.stream.get_or_init(||Stream::new(&self.tokens));
        let mut size=64usize;
        loop {
            let mut state=[0;22];
            state[..9].copy_from_slice(&[u32::try_from(self.pos).expect("syntax index limit"),u32::try_from(self.tokens.len()).expect("syntax index limit"),self.depth,u32::try_from(self.last).expect("syntax index limit"),
                self.opt_seq,u32::try_from(self.expression_ranges.len()).expect("syntax index limit"),self.stop_before_strict_eq as u32,self.cst.is_some() as u32,u32::try_from(anchor).expect("syntax index limit")]);
            let mut d=Store{rows:vec![0;4*size],cells:vec![0;5*size],ranges:vec![0;size*2],edges:vec![0;size],bytes:vec![0;size*4]};
            let mut side=vec![0;size*4];
            let mut events=vec![0;size*4];
            let mut msg=vec![0;1024+size*4];
            let r=syntax_ffi::cs_ex_parse(mode,&stream.0,&stream.1,&mut state,&mut d.rows,&mut d.cells,
                &mut d.ranges,&mut vec![0;size],&mut d.edges,&mut d.bytes,&mut vec![0;size*4],&mut side,&mut events,&mut msg)
                .unwrap_or_else(|e|panic!("K trap {e:?} at {:?} mode {mode}",self.tokens[self.pos]));
            if r.status==131 {panic!("source expression limit")}
            if r.status==100 {
                let max=u32::MAX as usize/5;
                assert!(size<max,"syntax storage limit");
                size=(size*2).min(max);
                continue;
            }
            self.pos=state[0] as usize;
            self.depth=state[2];
            self.last=state[3] as usize;
            self.opt_seq=state[4];
            #[cfg(test)] {self.expression_work+=state[15] as usize;}
            if let Some(sink)=&mut self.cst {
                use crate::cst::SyntaxKind::*;
                for a in events[..state[7] as usize*4].chunks_exact(4){
                    sink.record(a[0],a[1],match a[2]{
                        2=>BraceBlock,8=>SlashdashItem,21=>ParenArgs,22=>Attr,26=>MediaBlock,27=>OptionalType,30=>TernaryExpr,31=>HoleExpr,_=>unreachable!()
                    });
                }
            }
            self.expression_ranges.resize(state[5] as usize,(Span::default(),Span::default()));
            for a in side[..state[9] as usize*4].chunks_exact(4){
                let i=a[1];
                match a[0]{
                    0=>if i<=state[5]{self.expression_ranges[i as usize-1]=(stream.span(a[2]),stream.span(a[3]))},
                    1=>self.names.vnext_mut().holes.push(stream.span(i)),
                    2=>self.methods.push((stream.word(i),stream.span(i),self.in_block)),
                    3=>{
                        let span=stream.span(i);
                        self.retired.push(SyntaxError{id:"syntax-match-default",message:String::read(&d,a[2].into()),span});
                        self.edits.push(Edit::new(span,span,String::read(&d,a[3].into())));
                    }
                    4=>{
                        let name=stream.word(i);
                        let args=Vec::<Expr>::read(&d,a[2].into());
                        let first=if let Some(Expr::Ident(v,_))=args.first(){Some(v.as_bytes())}else{None};
                        let mut text=vec![0;name.len()*2+first.map_or(0,|v|v.len())+160];
                        let size=syntax_ffi::cs_method_form(name.as_bytes(),u32::try_from(args.len()).expect("syntax index limit"),first.is_some(),first.unwrap_or(b""),&mut text).unwrap();
                        let message=String::from_utf8(text[..size as usize].to_vec()).unwrap();
                        let mut edits=vec![0;9];
                        let mut dst=vec![0;name.len()+16];
                        let n=syntax_ffi::cs_ex_edits(&stream.0,&stream.1,i,a[3],u32::try_from(args.len()).expect("syntax index limit"),&mut edits,&mut dst).unwrap();
                        let edits=edits[..3*n as usize].chunks_exact(3).map(|row|{
                            let s=stream.span(row[0]);
                            Edit::new(s,s,std::str::from_utf8(&dst[row[1] as usize..row[2] as usize]).unwrap())
                        }).collect();
                        self.free.push((name,SyntaxError{id:"syntax-method-form",message,span:stream.span(i)},edits,self.in_block));
                    }
                    5=>{self.names.names.insert(stream.span(i),stream.span(a[2]));}
                    _=>panic!("bad effect {a:?}")
                }
            }
            if r.status!=0{
                return Err(SyntaxError{id:refusal(r.status),message:String::from_utf8(msg[..state[14] as usize].to_vec()).unwrap(),
                    span:Span::at(state[10],state[11],state[12],state[13])});
            }
            return Ok(T::read(&d,r.value.into()));
        }
    }
}
impl Read for (String, Vec<Node>) {
    fn read(d:&Store,id:u64)->Self {let a=d.row(id,185).1;(String::read(d,a[0]),Vec::read(d,a[1]))}
}
impl Parser<'_>{
    pub(super) fn suffix(&mut self,value:Expr)->R<Expr>{
        let (number,bits,mut at)=match &value{
            Expr::Number(n,at)=>(true,n.to_bits(),*at),
            _=>(false,0,value.span()),
        };
        let stream=self.stream.get_or_init(||Stream::new(&self.tokens));
        let mut dst=[0;360];
        let size=syntax_ffi::cs_ex_suffix(&stream.0,&stream.1,u32::try_from(self.pos).expect("syntax index limit"),number,bits,at.line,at.col,at.end_col,&mut dst).unwrap();
        if size==0{return Ok(value)}
        at.end_col=self.next().span.end_col;
        Ok(Expr::Str(String::from_utf8(dst[..size as usize].to_vec()).unwrap(),at))
    }
}
impl Parser<'_>{
    pub(super) fn request(&mut self,mode:u32,q:&mut [u32],arg:&str)->R<u32>{
        let stream=self.stream.get_or_init(||Stream::new(&self.tokens));
        q[0]=u32::try_from(self.pos).expect("syntax index limit");
        let mut msg=vec![0;1024+stream.1.len()*2+arg.len()];
        let r=syntax_ffi::cs_ex_next(mode,&stream.0[..self.tokens.len()*11],&stream.1,arg.as_bytes(),q,&mut msg).unwrap();
        self.pos=q[0] as usize;
        if q[28]!=0 {
            use crate::cst::SyntaxKind::*;
            self.cst.as_mut().unwrap().record(q[29],q[30],match q[28]{
                2=>BraceBlock,8=>SlashdashItem,21=>ParenArgs,22=>Attr,26=>MediaBlock,27=>OptionalType,_=>unreachable!()
            });
        }
        if r.status!=0{return Err(SyntaxError{id:refusal(r.status),span:Span::at(q[23],q[24],q[25],q[26]),
            message:String::from_utf8(msg[..q[27] as usize].to_vec()).unwrap()})}
        Ok(r.value)
    }
}
pub(super) fn bin_op(tag:u32)->BinOp{
    BinOp::read(&Store::default(),tag.into())
}
