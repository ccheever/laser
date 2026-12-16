use contract_syntax::{Expr, Span};
use exact_kernel_style::{StyleId, PropId};
use crate::controls_wire::Packet;
let mut p=Packet::project(27,tag,0,"",attrs,Span::default());
let tape=p.call(27)?;
let level=attrs.iter().find(|a|a.name=="aria-level").map(|a|&a.value);
let font=attrs.iter().rev().find(|a|a.name=="font").map(|a|&a.value);
let span=level.map_or_else(Span::default,Expr::span);
fn read(bytes:&mut std::slice::Iter<'_,u8>,src:Option<&Expr>,font:Option<&Expr>,span:Span)->Expr{
    let code=*bytes.next().unwrap();
    match code{
        4|5|7=>{
            let mut e=src.unwrap().clone();
            match &mut e{
                Expr::Ternary(_,a,b,_)|Expr::Match{some:a,none:b,..}=>{
                    **a=read(bytes,Some(a),font,span);
                    **b=read(bytes,Some(b),font,span);
                }
                Expr::Let{body,..}=>**body=read(bytes,Some(body),font,span),
                _=>unreachable!()
            }
            e
        }
        9=>Expr::Ternary(Box::new(read(bytes,font,None,span)),Box::new(read(bytes,src,None,span)),Box::new(read(bytes,src,None,span)),span),
        6=>Expr::None(span),
        0=>Expr::Bool(false,src.unwrap().span()),
        12=>Expr::Bool(true,src.unwrap().span()),
        _=>Expr::Str(crate::controls_wire::font_word(code).into(),span)
    }
}
let mut bytes=tape.iter();
while let Some(&row)=bytes.next(){
    match row{
        30=>{let code=self.expr_code(&Expr::Number(2.0,span),scope,locals)?;
             bindings.push(crate::prop_row(PropId::AccessibilityHeadingLevel,code,crate::IMPLIED));}
        250=>{let code=self.b.constant(&exact_plan::Value::Bool(true));
             bindings.push(crate::prop_row(PropId::FontShorthand,code,crate::IMPLIED));}
        64|65=>{let expr=read(&mut bytes,level,font,span);
             let code=self.expr_code(&expr,scope,locals)?;
             bindings.push(crate::style_row(StyleId::from_bit(row.into()).unwrap(),code,crate::IMPLIED));}
        _=>unreachable!()
    }
}
Ok(())
