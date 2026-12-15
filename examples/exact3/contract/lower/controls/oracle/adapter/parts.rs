use crate::controls_wire::{Packet,u};
let implied=|name:&str,value:&str,span|contract_syntax::Attr{name:name.into(),value:Expr::Str(value.into(),span),span,written:crate::IMPLIED};
let mut p=Packet::new(tag,alert as u8,"",attrs,span);
let class=self.class_rows(attrs).ok().flatten();
if let Some((_,rows))=class{
    p.data.truncate(18+tag.len());
    p.spans.truncate(2);
    p.attrs(attrs,&rows);
}
if p.call(10).unwrap().is_empty(){return None}
p.nodes(children,Some(self),false);
let b=p.call(10).unwrap();
if b.is_empty(){return None}
let mut out=vec![];
let mut i=b[0] as usize;
let m=u(&b[5..]);
let f=u(&b[9..]);
let title=u(&b[1..]);
let name=crate::controls_wire::text(&p.data[title+9..title+9+u(&p.data[title+5..])]);
if i!=0{
    let mut node=children[0].clone();
    let Node::Element{attrs,span,..}=&mut node else{unreachable!()};
    attrs.push(implied("alertPart","title",*span));out.push(node);
}
let group=|tag:&str,attrs,children|Node::Element{tag:tag.into(),positional:vec![],attrs,children,span,instance};
if m>0{
    out.push(group("column",vec![implied("alertPart","message",span),implied("role","group",span),implied("aria-label",&name,span)],children[i..i+m].to_vec()));
    i+=m;
}
out.extend_from_slice(&children[i..i+f]);i+=f;
out.push(group("row",vec![implied("alertPart","actions",span)],children[i..].to_vec()));
Some(out)
