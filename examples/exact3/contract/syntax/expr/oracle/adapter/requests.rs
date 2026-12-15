use super::*;
use crate::ast::vnext::{RefinementTarget,ScalarRefinement,RefinementKind,EnumVocab};
#[derive(Default)]
pub(super) struct Reply {
    pub name:String, pub span:Span, pub fields:Vec<Field>, pub variants:Vec<VariantDecl>,
    pub attrs:Vec<Attr>, pub arg:String, pub allow_expr:bool, pub ty:Option<TypeExpr>,
    pub types:Vec<TypeExpr>, pub target:Option<RefinementTarget>, pub refinement:Option<ScalarRefinement>, pub params:Vec<Param>,
    pub pos:Vec<Expr>,pub value:Option<Expr>,pub attr:Option<Attr>,pub flag:bool,pub out:Vec<Node>,pub body:Vec<Node>,pub child:Option<R<()>>,
}
impl Parser<'_>{
    pub(super) fn drive(&mut self,mode:u32,r:&mut Reply)->R<u32>{
        let mut q=vec![0;32+self.tokens.len()];
        q[17]=u32::try_from(self.view_depth).expect("syntax index limit");
        q[13]=r.flag as u32; q[14]=u32::try_from(r.attrs.len()).expect("syntax index limit"); q[16]=u32::try_from(r.body.len()).expect("syntax index limit"); q[31]=u32::try_from(r.pos.len()).expect("syntax index limit");
        q[19]=matches!(r.ty,Some(TypeExpr::Option(..))) as u32;
        q[20]=self.cst.is_some() as u32;
        q[23..27].copy_from_slice(&[r.span.line,r.span.col,r.span.end_col,r.span.source_id]);
        let depth=self.view_depth;
        let result=self.requests(mode,r,&mut q);
        self.view_depth=depth;
        result
    }
    fn requests(&mut self,mode:u32,r:&mut Reply,q:&mut [u32])->R<u32>{
        loop {
            let command=self.request(mode,q,&r.arg)?;
            // Decode node constructors by the kind and variant returned
            // by K. Parent and nested elements share tag zero.
            let op=match (q[27]>>8,q[27]&255) {
                (54,8)=>31, (54,7)=>32, (54,9)=>35, (54,12)=>42,
                (54,11)=>43, (54,10)=>45, (54,0)=>command,
                (91,1)=>18, (91,0)=>19,
                (54|91,tag)=>panic!("unknown output tag {tag}"),
                _=>command,
            };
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
                2=>{let mut scratch=Reply{name:r.name.clone(),arg:r.arg.clone(),..Default::default()}; self.discarding(|p|p.requests(mode,&mut scratch,q))?;}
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
                21|22|23|28=>{
                    let (name,span)=if op==21{self.platform_attr_name()}else{item(key)};
                    let value=match op{
                        23=>Expr::Ident(name.clone(),span),
                        28=>{let v=self.expr()?;self.apply_physical_unit(v)?}
                        _=>{
                            let v=self.attr_value()?;
                            let v=self.apply_physical_unit(v)?;
                            self.unquoted_unit(&name,&v)?;
                            self.record_extent(span);
                            v
                        }
                    };
                    q[16]=matches!(value,Expr::Str(..)|Expr::Template(..)) as u32;
                    q[23..27].copy_from_slice(&[span.line,span.col,span.end_col,span.source_id]);
                    q[14]=u32::try_from(name.len()).expect("syntax index limit");
                    r.arg=name.clone();
                    if q[8]==0{for attr in &r.attrs{r.arg.push_str(&attr.name);r.arg.push('\0');}}
                    r.attr=Some(Attr{name,value,span,written:true});
                }
                24=>r.pos.push(self.expr()?),
                25=>{
                    let mut a=r.attr.take().unwrap();
                    if q[31]==1{a.name=crate::ast::vnext::STYLE_LIST_ATTR.into()}
                    r.attrs.push(a)
                }
                26=>{
                    let (name,span)=item(key);
                    r.attrs.push(Attr{name,value:Expr::Bool(true,span),span,written:true});
                }
                27=>{let (name,span)=item(key);r.pos.push(Expr::Ident(name,span));}
                29=>r.child=Some(self.discarding(|p|p.node(&mut Vec::new()))),
                30=>self.names.vnext_mut().holes.push(tok(q[2]).span),
                31=>{r.out.push(Node::Hole(tok(q[2]).span));return Ok(op)}
                32=>{r.out.push(Node::Empty(r.span));return Ok(op)}
                33=>{
                    self.view_depth=q[17] as usize;
                    let (name,v,span)=self.parse_view_let_header(false)?;
                    r.name=name;r.value=Some(v);r.span=span;
                }
                34=>r.body=self.view_rest()?,
                35=>{
                    self.view_depth=q[17] as usize;
                    r.out.push(Node::Let{name:r.name.clone(),value:r.value.take().unwrap(),body:std::mem::take(&mut r.body),span:r.span});
                    return Ok(op)
                }
                36=>{
                    (r.name,r.span)=item(key);
                    r.value=Some(self.expr()?);
                }
                37=>{r.name=item(key).0;r.span=Span::at(q[23],q[24],q[25],q[26]);}
                38|44=>{
                    self.parse_paren_element_args(if op==44{"view"}else{&r.name},&mut r.pos,&mut r.attrs)?;
                    q[14]=u32::try_from(r.attrs.len()).expect("syntax index limit");
                }
                39=>r.value=Some(self.expr()?),
                40=>self.node_for(self.peek().span,&mut r.body)?,
                41=>{r.body=self.view_block()?;q[16]=u32::try_from(r.body.len()).expect("syntax index limit");}
                42=>{r.out.push(Node::Slot{name:Some(r.name.clone()),span:r.span});return Ok(op)}
                43=>{
                    r.out.push(Node::Section{name:r.name.clone(),attrs:std::mem::take(&mut r.attrs),when:r.value.take(),body:std::mem::take(&mut r.body),span:r.span});
                    return Ok(op)
                }
                45=>{
                    r.out.push(Node::WithStyle{attrs:std::mem::take(&mut r.attrs),body:std::mem::take(&mut r.body),span:tok(q[2]).span});
                    return Ok(op)
                }
                46=>r.arg=super::vnext::canonical_html_tag(std::mem::take(&mut r.arg)),
                47=>r.body.insert(0,Node::Element{tag:"text".into(),positional:vec![r.pos.remove(0)],attrs:vec![],children:vec![],span:r.span,instance:0}),
                48=>r.arg=super::view::heading_tag(std::mem::take(&mut r.arg),r.span,&mut r.attrs)?,
                49=>{
                    self.record_extent(r.span);
                    r.out.push(Node::Element{tag:r.arg.clone(),positional:std::mem::take(&mut r.pos),attrs:std::mem::take(&mut r.attrs),children:std::mem::take(&mut r.body),span:r.span,instance:0});
                    return Ok(op)
                }
                10=>r.types.push(self.type_expr()?),
                11=>{r.ty=Some(TypeExpr::Action(None,r.span));return Ok(op)}
                12=>{
                    r.ty=Some(TypeExpr::Action(Some(std::mem::take(&mut r.types)),if q[13]==1{tok(key).span}else{r.span}));
                    if mode==9{return Ok(op)}
                }
                13=>{self.parse_optional_refinement(RefinementTarget::Prop{component:r.name.clone(),prop:item(key).0})?;}
                14=>{
                    let pair=(r.name.clone(),item(key).0);
                    let value=self.expr()?;
                    self.names.vnext_mut().prop_defaults.insert(pair,value);
                }
                15=>{
                    let (name,span)=item(key);
                    r.params.push(Param{name,ty:r.ty.take(),span});
                }
                16=>self.names.vnext_mut().named_slots.entry(r.name.clone()).or_default().push(item(key).0),
                17=>r.ty=Some(TypeExpr::Option(Box::new(r.ty.take().unwrap()),r.span)),
                18|19=>{
                    let float=|i:usize|f64::from_bits(q[i] as u64 | (q[i+1] as u64)<<32);
                    let kind=if op==18{RefinementKind::NonEmpty}else{RefinementKind::Range{min:float(6),max:float(14)}};
                    let row=ScalarRefinement{kind,span:tok(q[2]).span,target:r.target.take().unwrap()};
                    self.names.vnext_mut().refinements.push(row.clone());
                    r.refinement=Some(row);
                    return Ok(op)
                }
                20=>{
                    let values=q[32..32+q[5] as usize].iter().map(|&i|item(i).0).collect();
                    let default=(key!=u32::MAX).then(||item(key).0);
                    self.names.vnext_mut().enum_vocabs.insert(r.name.clone(),EnumVocab{values,default,span:r.span});
                    return Ok(op)
                }
                _=>panic!("bad request {mode}/{op}")
            }
        }
    }
}
pub(super) fn wrap(list:Expr,each:Node,empty:Vec<Node>,span:Span)->Node{
    let mut ops=[0;24];
    let mut dst=[0;16];
    let n=syntax_ffi::cs_p_wrap_for_empty(&mut ops,&mut dst).unwrap();
    let mut expressions=vec![Some(list)];
    let mut branches=[Some(vec![each]),Some(empty)];
    for row in ops.chunks_exact(6){
        let mut take=|i:usize|expressions[row[i] as usize].take().unwrap();
        let value=match (row[0],row[1]){
            (58,10)=>Expr::Call(String::from_utf8(dst[..n as usize].to_vec()).unwrap(),vec![take(2)],span),
            (58,0)=>Expr::Number(f64::from_bits(row[2] as u64 | (row[3] as u64)<<32),span),
            (58,13)=>Expr::Binary(super::bridge::bin_op(row[2]),Box::new(take(3)),Box::new(take(4)),span),
            (54,3)=>return Node::When{tag:row[2],cond:take(3),then:branches[row[4] as usize].take().unwrap(),
                otherwise:branches[row[5] as usize].take().unwrap(),span},
            _=>panic!("invalid constructor record {row:?}")
        };
        expressions.push(Some(value));
    }
    unreachable!()
}
