use super::*;
use crate::ast::vnext::RefinementTarget;
#[derive(Default)]
pub(super) struct Reply {
    pub name:String, pub span:Span, pub fields:Vec<Field>, pub variants:Vec<VariantDecl>,
    pub attrs:Vec<Attr>, pub arg:String, pub allow_expr:bool, pub ty:Option<TypeExpr>,
}
impl Parser<'_>{
    pub(super) fn drive(&mut self,mode:u32,r:&mut Reply)->R<u32>{
        let mut q=vec![0;32+self.tokens.len()];
        q[17]=self.view_depth as u32;
        q[20]=self.cst.is_some() as u32;
        q[23..27].copy_from_slice(&[r.span.line,r.span.col,r.span.end_col,r.span.source_id]);
        self.requests(mode,r,&mut q)
    }
    fn requests(&mut self,mode:u32,r:&mut Reply,q:&mut [u32])->R<u32>{
        loop {
            let op=self.request(mode,q,&r.arg)?;
            let tok=|i:u32|&self.tokens[i as usize];
            let item=|i:u32|{
                let t=tok(i);
                let name=match &t.kind{TokenKind::Ident(s)|TokenKind::Str(s)=>s.clone(),_=>unreachable!()};
                (name,t.span)
            };
            let key=q[4];
            match op {
                0|3=>return Ok(op),
                1=>{
                    r.name=item(q[3]).0;
                    r.span=tok(q[2]).span;
                    self.names.names.insert(r.span,tok(q[3]).span);
                }
                2=>{self.discarding(|p|p.requests(mode,r,q))?;}
                4=>r.ty=Some(self.type_expr()?),
                5=>{
                    let field=if q[8]==0{item(key).0}else{String::new()};
                    self.parse_optional_refinement(RefinementTarget::ShapeField{shape:r.name.clone(),field})?;
                }
                6=>{
                    let (name,span)=item(key);
                    r.fields.push(Field{name,span,ty:r.ty.take().unwrap()});
                }
                7=>{
                    let (name,span)=item(q[11]);
                    let fields=std::mem::take(&mut r.fields);
                    if q[8]==0{r.variants.push(VariantDecl{name,span,fields});}
                }
                8=>{
                    let (value,at)=item(key);
                    r.span=Span::at(q[23],q[24],q[25],q[26]);
                    r.attrs.push(Attr{name:"id".into(),value:Expr::Str(value,at),span:r.span,written:true});
                    return Ok(op);
                }
                9=>r.attrs=self.parse_indented_style_rows_pub(&format!("{} when",r.arg),r.allow_expr)?.0,
                90=>{}
                _=>panic!("bad request {mode}/{op}")
            }
        }
    }
}
