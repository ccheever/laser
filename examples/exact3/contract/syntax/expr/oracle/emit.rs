use super::*;
trait Emit { fn emit(&self,w:&mut Vec<u8>); }
impl Emit for u64 {
    fn emit(&self,w:&mut Vec<u8>){w.push(0);w.extend(self.to_le_bytes());}
}
impl Emit for u32 { fn emit(&self,w:&mut Vec<u8>){(*self as u64).emit(w)} }
impl Emit for std::num::NonZeroU32 {fn emit(&self,w:&mut Vec<u8>){self.get().emit(w)}}
impl Emit for f64 { fn emit(&self,w:&mut Vec<u8>){self.to_bits().emit(w)} }
impl Emit for bool { fn emit(&self,w:&mut Vec<u8>){(*self as u32).emit(w)} }
impl<T:Emit> Emit for Option<T>{
    fn emit(&self,w:&mut Vec<u8>){if let Some(x)=self{x.emit(w)}else{u32::MAX.emit(w)}}
}
impl<T:Emit> Emit for Vec<T>{
    fn emit(&self,w:&mut Vec<u8>){
        w.push(2);w.extend((self.len() as u32).to_le_bytes());
        for v in self { v.emit(w); }
    }
}
impl Emit for String{
    fn emit(&self,w:&mut Vec<u8>){w.push(1);w.extend((self.len() as u32).to_le_bytes());w.extend(self.as_bytes());}
}
impl Emit for Span {
    fn emit(&self,w:&mut Vec<u8>){
        w.extend([3,2,0,5]);
        for v in [self.line,self.col,self.end_col,self.source_id,self.expression.map_or(0,|x|x.get())]{v.emit(w);}
    }
}
impl Emit for (String,Vec<Node>) {
    fn emit(&self,w:&mut Vec<u8>){w.extend([3,185,0,2]);self.0.emit(w);self.1.emit(w)}
}
impl Emit for (String,Span) {
    fn emit(&self,w:&mut Vec<u8>){w.extend([3,172,0,2]);self.0.emit(w);self.1.emit(w)}
}
include!("encode.rs");

fn result<T:Emit>(r:R<T>, w:&mut Vec<u8>)->R<()> {r.map(|v|v.emit(w))}
pub(super) fn observe(src:&str,mode:u32)->Vec<u8>{
    let mut p=Parser::new(Lexer::tokenize_at(src,Span::at(2,3,3,17)).unwrap());
    p.cst=Some(blocks::CstSink::default());
    let mut payload=vec![];
    let r=match mode{
        0=>result(p.expr(),&mut payload),
        1=>result(p.parse_match_pattern(p.peek().span),&mut payload),
        2=>{let at=p.next().span;result(p.id_type(at),&mut payload)}
        3=>result(p.parse_duration_expr(),&mut payload),
        4=>result(p.arrow_params(),&mut payload),
        _=>panic!()
    };
    let mut w=vec![];
    let mut put=|a:&[u32]|for i in a{w.extend(i.to_le_bytes())};
    let events=p.cst.unwrap().events;
    put(&[mode,p.pos as u32,p.depth,p.last as u32,p.opt_seq,p.expression_ranges.len() as u32,events.len() as u32]);
    if let Err(e)=r{
        let code=include_str!("errors.tsv").lines().find_map(|s|{
            let (n,id)=s.split_once(' ')?;
            (e.id==id).then(||n.parse::<u32>().unwrap())
        }).unwrap_or_else(||panic!("{e}"));
        put(&[code,e.span.line,e.span.col,e.span.end_col,e.span.source_id,e.message.len() as u32]);
        payload=e.message.into_bytes();
    }else{put(&[0,0,0,0,0,0]);}
    for event in events{put(&[event.start_raw,event.end_raw,event.kind as u32,event.seq]);}
    for (a,b) in p.expression_ranges{
        for s in [a,b]{put(&[s.line,s.col,s.end_col,s.source_id]);}
    }
    w.extend(payload);
    w
}
impl<T:Emit> Emit for Box<T> {fn emit(&self,w:&mut Vec<u8>){(**self).emit(w)}}
