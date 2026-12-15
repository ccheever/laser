use super::*;
use crate::group_bridge::*;
struct Edits<'a>{
    wire:&'a Wire,
    root:&'a Node,
    attrs:&'a [Attr],
    span:Span,
    class:ClassRows<'a>,
}
impl Edits<'_>{
    fn condition(&self,p:u32)->Expr{
        let i=self.wire.2.iter().position(|x|*x==p).unwrap();
        let Node::When{cond,..}=Node::walk(std::slice::from_ref(self.root)).nth(i).unwrap() else{unreachable!()};
        cond.clone()
    }
    fn expr(&self,v:&mut &[u8],span:Span)->Expr{
        match v[0]{
            b'R'=>{take(v,1);self.expr(v,self.span)}
            b'f'|b'?'=>{
                let flag=take(v,1)[0]==b'f';
                let index=word(v);
                let (c,at)=if flag{(self.attrs[index as usize].value.clone(),self.span)}else{(self.condition(index),span)};
                Expr::Ternary(Box::new(c),Box::new(self.expr(v,at)),Box::new(self.expr(v,span)),at)
            }
            _=>expression(v,None,span),
        }
    }
    fn sheet(&self,v:&mut &[u8],span:Span)->Vec<Attr>{
        let mut rows=vec![];
        while v[0]!=0{
            let name=string(v);
            rows.push(Attr{name,value:self.expr(v,span),written:crate::IMPLIED,span});
        }
        take(v,1);rows
    }
    fn part(&self,n:&Node,v:&mut &[u8])->Node{
        let mut r=n.clone();
        if v[0]==b'F'{
            take(v,1);
            let i=word(v) as usize;
            let grow=f64::from_le_bytes(take(v,8).try_into().unwrap());
            let Node::Element{attrs,..}=&mut r else{unreachable!()};
            let a=attrs.remove(i);
            attrs.splice(i..i,[("flex-grow",grow),("flex-shrink",1.)].map(|(key,n)|Attr{name:key.into(),value:Expr::Number(n,a.span),..a.clone()}));
        }
        match take(v,1)[0]{
            b'='=>r,
            b'T'=>title::title_face(&r),
            b'C'=>cell::column(&r,self.attrs,self.class),
            b'B'=>{for c in r.child_lists_mut().flatten(){*c=self.part(c,v)}r}
            kind @ (b'L'|b'W')=>{
                let Node::Element{span,attrs,..}=&mut r else{unreachable!()};
                let sheet=self.sheet(v,*span);
                if kind==b'L'{return lines::stack_of_lines(&r,sheet)}
                attrs.splice(..0,sheet);r
            }
            _=>unreachable!(),
        }
    }
    fn count(&self,v:&mut &[u8])->Count{
        let p=word(v);let a=word(v) as usize;let b=word(v) as usize;
        if p==u32::MAX{Count::Known(a)}else{Count::Cond(self.condition(p),a,b)}
    }
}
pub(super) fn apply(node:&Node,class:ClassRows<'_>,w:&Wire,mut v:&[u8])->Node{
    if v.is_empty(){return node.clone()}
    let Node::Element{attrs,children,span,..}=node else{unreachable!()};
    let edits=Edits{wire:w,root:node,attrs,span:*span,class};
    let mode=take(&mut v,1)[0];
    let sheet=edits.sheet(&mut v,*span);
    let mut out=node.clone();
    let Node::Element{attrs:rows,children:parts,..}=&mut out else{unreachable!()};
    rows.splice(..0,sheet);
    if mode==3{*parts=lines::stack_lines(children,attrs)}
    if mode>=4{
        let grow=edits.expr(&mut v,*span);
        let mut counts=vec![];
        let mut count=Count::Known(0);
        for child in parts.iter_mut(){
            *child=edits.part(child,&mut v);
            let next=edits.count(&mut v);
            counts.push((count,next.clone()));count=next
        }
        let boxed=value::boxed(children,std::mem::take(parts),&counts,mode&2!=0,mode&1!=0,grow,*span);
        *parts=boxed.iter().map(|n|actions::disclosure(class.cx,n)).collect();
    }
    assert!(v.is_empty());out
}
