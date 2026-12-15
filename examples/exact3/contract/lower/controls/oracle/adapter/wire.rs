use crate::{LowerError, Lowerer};
use contract_syntax::{Node, Expr, Attr, Span, TemplatePart, UnOp};

#[derive(Default)]
pub(crate) struct Packet {
    pub data:Vec<u8>,
    pub spans: Vec<(usize,Span)>,
}
pub(crate) fn u(data:&[u8])->usize{
    u32::from_le_bytes(data[..4].try_into().unwrap()) as usize
}
pub(crate) fn text(data:&[u8])->String{String::from_utf8(data.to_vec()).unwrap()}
impl Packet {
    pub fn new(tag:&str,flag:u8,arg:&str,attrs:&[Attr],span:Span)->Self{
        let mut p=Self::default();
        p.open(flag,tag,span);
        p.atom(0,arg,span);
        p.attrs(attrs,&[]);
        p
    }
    pub fn open(&mut self, k:u8,s:&str,span:Span)->usize{
        let i=self.data.len();
        self.spans.push((i,span));
        self.data.extend([0,0,0,0,k]);
        self.data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        self.data.extend(s.as_bytes());
        i
    }
    pub fn close(&mut self,i:usize){
        let n=u32::try_from(self.data.len()).unwrap().to_le_bytes();
        self.data[i..i+4].copy_from_slice(&n)
    }
    pub fn atom(&mut self,k:u8,s:&str,span:Span){
        let i=self.open(k,s,span);
        self.close(i)
    }
    pub fn expr(&mut self,e:&Expr){
        use Expr::*;
        let sp=e.span();
        let k=match e{
            Str(s,_)=>return self.atom(1,s,sp),
            Ident(s,_)=>return self.atom(2,s,sp),
            Call(s,..)=>return self.atom(3,s,sp),
            Ternary(..)=>4,Let{..}=>5,None(..)=>6,Match{..}=>7,Typed(..)=>8,EnumMatch{..}=>9,
            Number(n,_)=>return self.atom(10,&n.to_string(),sp),
            Unary(UnOp::Neg,_,_)=>11,
            Template(parts,_)=>return self.atom(12, match parts.first(){Option::Some(TemplatePart::Text(s))=>s,_=>""},sp),
            _=>0,
        };
        let i=self.open(k,"",sp);
        match e{
            Ternary(_,a,b,_)|Match{some:a,none:b,..}=>{self.expr(a);self.expr(b);}
            Let{body,..}|Typed(body,..)|Unary(UnOp::Neg,body,_)=>self.expr(body),
            EnumMatch{arms,..}=>for arm in arms{self.expr(&arm.body)},
            _=>{}
        }
        self.close(i)
    }
    pub fn attrs(&mut self,attrs:&[Attr],class:&[Attr]){
        let i=self.open(0,"",Span::default());
        for (c,a) in class.iter().map(|a|(2,a)).chain(attrs.iter().map(|a|(0,a))){
            let j=self.open(c+u8::from(a.written),&a.name,a.span);
            self.expr(&a.value);
            self.close(j);
        }
        self.close(i)
    }
    pub fn nodes(&mut self,nodes:&[Node],lower:Option<&Lowerer<'_>>,omit:bool){
        let i=self.open(0,"",Span::default());
        for node in nodes{
            if let Node::Element{tag,attrs,children,positional,span,..}=node{
                let p=self.open(1,tag,*span);
                let stripped=lower.filter(|_|omit).and_then(|l|l.without_inherited(attrs));
                let attrs=stripped.as_deref().unwrap_or(attrs);
                let class=lower.and_then(|l|l.class_rows(attrs).ok().flatten());
                self.attrs(attrs,class.as_ref().map_or(&[],|(_,a)|a.as_slice()));
                let pos=self.open(0,"",*span);
                for e in positional{self.expr(e)}
                self.close(pos);
                self.nodes(children,lower,omit);
                self.close(p);
            }else{
                let kind=match node{
                    Node::When{..}=>2,Node::Match{..}=>3,Node::MatchArms{..}=>4,Node::Let{..}=>5,
                    Node::WithStyle{..}=>6,Node::Section{..}=>7,Node::Each{..}=>8,Node::Use{..}=>9,
                    Node::Children{..}=>10,Node::Slot{..}=>11,_=>12};
                let p=self.open(kind,"",node.span());
                for list in node.child_lists(){self.nodes(list,lower,omit)}
                self.close(p)
            }
        }
        self.close(i)
    }
}
impl Packet{
    pub fn attr_index(&self,pos:usize)->usize{
        let arg=9+u(&self.data[5..]);
        let mut i=u(&self.data[arg..])+9;
        let mut n=0;
        while i<pos{n+=1;i=u(&self.data[i..]);}
        assert_eq!(i,pos);
        n
    }
}
pub const KINDS:[Option<&str>;10]=[None,Some("button"),Some("select"),Some("checkbox"),Some("radio"),Some("file"),Some("range"),Some("date"),Some("time"),Some("datetime-local")];
pub const CONTEXT:[Option<&str>;5]=[None,Some("a `canvas`"),Some("a native button"),Some("a custom `button`"),Some("a menu row (put the button directly in the popover or its section)")];
pub fn context(s:Option<&str>)->u8{CONTEXT.iter().position(|v|*v==s).unwrap() as u8}
impl Packet{
    pub fn span(&self,i:usize)->Span{self.spans.iter().find(|(p,_)|*p==i).unwrap().1}
}
impl Packet {
    pub fn native(&mut self,lower:&Lowerer<'_>,attrs:&[Attr],children:&[Node]){
        self.nodes(children,Some(lower),true);
        let at=self.open(0,"",Span::default());
        for ic in &lower.cx.icons{self.atom(0,&ic.name,Span::default())}
        self.close(at);
        let at=self.open(0,"",Span::default());
        for a in attrs{
            let i=self.open(0,"",a.span);
            for row in crate::tags::rows(a){
                use exact_kernel_style::StyleId;
                if !matches!(row,StyleId::Transition|StyleId::Animation|StyleId::ExitAnimation){continue}
                let mut todo=vec![&a.value];
                while let Some(e)=todo.pop(){
                    match e{
                        Expr::Ternary(_,a,b,_)=>{todo.push(b);todo.push(a)}
                        Expr::Let{body,..}=>todo.push(body),
                        Expr::Str(s,_) if row==StyleId::Transition=>{
                            if let Ok(t)=exact_motion::Transitions::parse(s){
                                let r=self.open(1,"",a.span);
                                for tr in t.0{
                                    let code=match tr.property{exact_motion::TransitionProperty::Property(p)=>p as u8,_=>255};
                                    self.atom(code,"",a.span)
                                }
                                self.close(r);
                            }
                        }
                        Expr::Str(s,_)=>{
                            if let Ok(anims)=exact_motion::Animations::parse(s){
                                for anim in anims.0{
                                    let r=self.open(2,&anim.name,a.span);
                                    if let Some(ps)=lower.keyframes.get(&anim.name){for p in ps{self.atom(*p as u8,"",a.span)}}
                                    else{self.atom(255,"",a.span)}
                                    self.close(r);
                                }
                            }
                        }
                        _=>{}
                    }
                }
            }
            self.close(i);
        }
        self.close(at);
    }
}
