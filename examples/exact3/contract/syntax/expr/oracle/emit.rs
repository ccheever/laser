use super::*;
trait Emit { fn emit(&self,w:&mut Vec<u8>); }
impl Emit for u64 {
    fn emit(&self,w:&mut Vec<u8>){w.push(0);w.extend(self.to_le_bytes());}
}
impl Emit for u32 { fn emit(&self,w:&mut Vec<u8>){(*self as u64).emit(w)} }
impl Emit for std::num::NonZeroU32 {fn emit(&self,w:&mut Vec<u8>){self.get().emit(w)}}
impl Emit for f64 { fn emit(&self,w:&mut Vec<u8>){(if self.is_nan(){f64::NAN.to_bits()}else{self.to_bits()}).emit(w)} }
impl Emit for bool { fn emit(&self,w:&mut Vec<u8>){(*self as u32).emit(w)} }
impl<T:Emit> Emit for Option<T>{
    fn emit(&self,w:&mut Vec<u8>){if let Some(x)=self{x.emit(w)}else{u32::MAX.emit(w)}}
}
impl<T:Emit> Emit for Vec<T>{
    fn emit(&self,w:&mut Vec<u8>){
        w.push(2);w.extend(u32::try_from(self.len()).unwrap().to_le_bytes());
        for v in self { v.emit(w); }
    }
}
impl Emit for String{
    fn emit(&self,w:&mut Vec<u8>){w.push(1);w.extend(u32::try_from(self.len()).unwrap().to_le_bytes());w.extend(self.as_bytes());}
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
        5=>result(p.arrow(),&mut payload),
        _=>panic!()
    };
    let mut w=vec![];
    let mut put=|a:&[u32]|for i in a{w.extend(i.to_le_bytes())};
    let events=p.cst.unwrap().events;
    put(&[mode,u32::try_from(p.pos).unwrap(),p.depth,u32::try_from(p.last).unwrap(),p.opt_seq,u32::try_from(p.expression_ranges.len()).unwrap(),u32::try_from(events.len()).unwrap()]);
    if let Err(e)=r{
        let code=include_str!("errors.tsv").lines().find_map(|s|{
            let (n,id)=s.split_once(' ')?;
            (e.id==id).then(||n.parse::<u32>().unwrap())
        }).unwrap_or_else(||panic!("{e}"));
        put(&[code,e.span.line,e.span.col,e.span.end_col,e.span.source_id,u32::try_from(e.message.len()).unwrap()]);
        payload=e.message.into_bytes();
    }else{put(&[0,0,0,0,0,0]);}
    put(&[u32::try_from(p.names.vnext_mut().holes.len()).unwrap(),u32::try_from(p.methods.len()).unwrap(),u32::try_from(p.retired.len()).unwrap(),u32::try_from(p.free.len()).unwrap(),u32::try_from(p.names.names.len()).unwrap()]);
    for event in events{put(&[event.start_raw,event.end_raw,event.kind as u32,event.seq]);}
    for (a,b) in p.expression_ranges{
        for s in [a,b]{put(&[s.line,s.col,s.end_col,s.source_id]);}
    }
    w.extend(payload);
    w
}
impl<T:Emit> Emit for Box<T> {fn emit(&self,w:&mut Vec<u8>){(**self).emit(w)}}

// Projections for continuation tests. Child grammars use one-token
// types and values, so their input and consumed interval are explicit.
pub(super) fn surface(src:&str,mode:u32)->Vec<u8>{
    use crate::ast::vnext::{RefinementTarget,RefinementKind};
    let mut p=Parser::new(Lexer::tokenize_at(src,Span::at(2,3,3,17)).unwrap());
    let at=p.peek().span;
    let mut attrs=vec![];
    let mut nodes=vec![];
    let mut pos=vec![];
    let mut bits=[0u64;2];
    let outcome:R<usize>=(||Ok(match mode{
        1=>p.slate_type_decl()?.fields.len(),
        2=>p.slate_enum_eq_decl()?.variants.len(),
        3=>{let tag=p.next();p.eat_tag_hash_id(tag.span,&mut attrs)?;attrs.len()}
        4=>{p.parse_slate_style_when("owner",true,&mut attrs)?;attrs.len()}
        5=>{p.eat_block_colon_newline()?;0}
        6=>{p.next();matches!(p.apply_optional_suffix(TypeExpr::Named("x".into(),at),at)?,TypeExpr::Option(..)) as usize}
        7=>match p.parse_optional_refinement(RefinementTarget::Prop{component:"C".into(),prop:"x".into()})?.map(|v|v.kind){
            None=>0,
            Some(RefinementKind::NonEmpty)=>1,
            Some(RefinementKind::Range{min,max})=>{bits=[min.to_bits(),max.to_bits()];2}
        },
        8=>{
            p.parse_enum_vocab("X".into(),at)?;
            let v=&p.names.vnext_mut().enum_vocabs["X"];
            v.values.len()+100*v.default.as_ref().map_or(0,|x|1+v.values.iter().position(|a|a==x).unwrap())
        }
        9=>match p.parse_action_type(at)?{TypeExpr::Action(Some(v),_)=>v.len()+1,TypeExpr::Action(None,_)=>0,_=>unreachable!()},
        10=>p.parse_component_inline_params("C")?.len(),
        12=>{p.parse_paren_element_args("text",&mut pos,&mut attrs)?;attrs.len()+100*pos.len()}
        13=>p.parse_component_call_args()?.len(),
        15=>{p.node_hole(&mut nodes)?;nodes.len()}
        16=>{p.node_empty(at,&mut nodes)?;nodes.len()}
        18=>{p.parse_view_let_header(false)?;0}
        19=>{p.node_section(false,&mut nodes)?;if matches!(nodes[0],Node::Slot{..}){1}else{2}}
        20=>{p.node_with_style(false,&mut nodes)?;nodes.len()}
        _=>panic!()
    }))();
    let mut w=vec![];
    let mut put=|a:&[u32]|for i in a{w.extend(i.to_le_bytes())};
    put(&[mode,u32::try_from(p.pos).unwrap()]);
    match outcome{
        Ok(count)=>{put(&[0,u32::try_from(count).unwrap()]);for b in bits{w.extend(b.to_le_bytes())}},
        Err(e)=>{
            let code=include_str!("errors.tsv").lines().find_map(|s|{
                let (n,id)=s.split_once(' ')?;
                (e.id==id).then(||n.parse::<u32>().unwrap())
            }).unwrap_or_else(||panic!("{e}"));
            put(&[code,e.span.line,e.span.col,e.span.end_col,e.span.source_id]);
            w.extend(e.message.as_bytes());
        }
    }
    w
}
