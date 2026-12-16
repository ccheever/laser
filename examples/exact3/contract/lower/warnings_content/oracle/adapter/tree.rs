// Preorder projection. Keep occurrence handles even when Span equality
// identifies two source ranges. The original tree outlives the call.
use contract_syntax::{Attr,BinOp,Expr,Node,Span,TemplatePart};
use contract_types::Checked;

#[derive(Default)]
pub struct Tree {
    pub data: Vec<u8>,
    pub sites: Vec<Span>,
    parent: u32,
}
// Project TypeExpr just as for Expr. Nested type source locations are not
// part of the type payload, even on synthetic arguments from expansion.
fn type_fields(ty:&contract_syntax::TypeExpr)->String {
    use contract_syntax::TypeExpr::*;
    match ty {
        Enum(v,_)=>format!("enum{v:?}"),
        Id(n,c,_)=>format!("id{n:?}{c:?}"),
        Named(n,_)=>format!("named{n:?}"),
        Option(t,_)=>format!("option({})",type_fields(t)),
        List(t,_)=>format!("list({})",type_fields(t)),
        BoundedList(t,n,_)=>format!("bounded{n}({})",type_fields(t)),
        Action(args,_)=>format!("action{:?}",args.as_ref().map(|ts|ts.iter().map(type_fields).collect::<Vec<_>>())),
        Infer(_)=>"infer".into()
    }
}
impl Tree {
    pub fn new() -> Self {
        let mut t=Self::default();
        t.start(0,"",Span::default());
        t
    }
    fn pos(&self)->u32 { self.data.len().try_into().expect("warning projection exceeds u32") }
    fn extent(&self,n:usize)->u32{
        let len=u32::try_from(n).expect("warning payload exceeds u32");
        self.pos().checked_add(21).and_then(|at|at.checked_add(len)).expect("warning projection exceeds u32");
        len
    }
    pub fn start(&mut self,kind:u8,text:&str,span:Span) {
        let at=self.pos();
        for v in [0,self.parent,0,self.extent(text.len()),u32::try_from(self.sites.len()).unwrap()] {
            self.data.extend(v.to_le_bytes());
        }
        self.sites.push(span);
        self.data.push(kind);
        self.data.extend(text.as_bytes());
        self.parent=at;
    }
    pub fn end(&mut self) {
        let p=self.parent as usize;
        let n=self.pos();
        self.data[p..p+4].copy_from_slice(&n.to_le_bytes());
        self.parent=u32::from_le_bytes(self.data[p+4..p+8].try_into().unwrap());
    }
    pub fn leaf(&mut self,kind:u8,text:&str,span:Span) {
        self.start(kind,text,span);
        self.end();
    }
    pub fn expr(&mut self,e:&Expr) {
        use Expr::*;
        let payload;
        let (kind,name):(_, &str)=match e {
            Str(s,_) => (20,s),
            Template(..) => (21,""),
            Ident(s,_) => (23,s),
            Call(s,..) => (24,s),
            Member(_,s,_) => (25,s),
            Ternary(..) => (26,""),
            Match{var,..} => (27,var),
            Let{name,..} => (28,name),
            Bool(false,_) => (29,""),
            Bool(true,_) => (30,""),
            Binary(BinOp::Add,..) => (31,""),
            Number(n,_) => { payload=format!("{:016x}",n.to_bits()); (32,&payload) },
            Binary(op,..) => {payload=format!("{op:?}");(33,&payload)},
            Unary(op,..) => {payload=format!("{op:?}");(34,&payload)},
            NamedArg(s,..) => (35,s),
            List(..) => (36,""),
            None(..) => (37,""),
            Some(..) => (38,""),
            RecordUpdate{..} => (39,""),
            Arrow{params,..} => {payload=format!("{params:?}"); (40,&payload)},
            Typed(_,ty,_) => {payload=type_fields(ty);(41,&payload)},
            EnumVariant{enum_name,variant,..} => {payload=format!("{enum_name:?}{variant:?}"); (42,&payload)},
            ParseId{entity,carrier,..} => {payload=format!("{entity:?}{carrier:?}");(43,&payload)},
            OutcomeIs{variant,..} => {payload=format!("{variant:?}");(44,&payload)},
            Hole(..) => (45,""),
            EnumMatch{arms,outcome,..} => {payload=format!("{:?}{:?}",outcome.as_ref().map(|o|(&o.name,o.is_mutation,o.gate.is_some())),arms.iter().map(|a|&a.pattern).collect::<Vec<_>>()); (46,&payload)},
        };
        self.start(kind,name,e.span());
        if let Template(parts,_) = e {
            for part in parts {
                match part {
                    TemplatePart::Text(s)=>self.leaf(22,s,e.span()),
                    TemplatePart::Expr(x)=>self.expr(x),
                }
            }
        } else {
            for x in e.operands() { self.expr(x); }
        }
        self.end();
    }
    pub fn attrs(&mut self,attrs:&[Attr]) {
        for a in attrs {
            self.start(if a.written {10} else {11}, &a.name,a.span);
            self.expr(&a.value);
            self.end();
        }
    }
    pub fn nodes(&mut self,nodes:&[Node]) {
        for n in nodes {
            match n {
                Node::Element{tag,attrs,positional,span,..}=>{
                    self.start(1,tag,*span);
                    for x in positional {self.expr(x);}
                    self.attrs(attrs);
                }
                Node::Use{name,args,span,..}=>{
                    self.start(2,name,*span);
                    self.attrs(args);
                }
                Node::Children{span}=>self.start(3,"",*span),
                Node::WithStyle{attrs,span,..}=>{
                    self.start(4,"",*span);
                    self.attrs(attrs);
                }
                Node::Section{attrs,when,span,..}=>{
                    self.start(4,"",*span);
                    self.attrs(attrs);
                    if let Some(e)=when {self.expr(e);}
                }
                _=>{
                    self.start(4,"",n.span());
                    for e in n.exprs(){self.expr(e);}
                }
            }
            for list in n.child_lists(){self.nodes(list);}
            self.end();
        }
    }
    pub fn components(&mut self,checked:&Checked<'_>){
        for c in &checked.file.components {
            self.start(5,&c.name,Span::default());
            for p in &c.props {self.leaf(12,&p.name,Span::default());}
            self.nodes(&c.view);
            self.end();
        }
    }
}
impl Tree {
    pub fn element(tag:&str,attrs:&[Attr],span:Span,children:&[Node])->Self{
        let mut t=Self::new();
        t.start(1,tag,span);
        t.attrs(attrs);
        t.nodes(children);
        t.end();
        t
    }
    pub fn group(attrs:&[Attr],children:&[Node],span:Span,view:&[Node])->Self{
        let mut t=Self::element("",attrs,span,children);
        t.nodes(view);
        t
    }
}
impl Tree {
    fn statements(&mut self,body:&[contract_syntax::Stmt]){
        use contract_syntax::Stmt::*;
        for s in body {
            match s {
                Assign{target,expr,..}=>self.binding(8,target,expr),
                Let{expr,..}=>self.binding(7,"",expr),
                Send{args,..}|Command{args,..}=>for x in args {self.binding(7,"",x);},
                If{cond,then,otherwise,..}=>{
                    self.binding(7,"",cond);
                    self.statements(then);
                    self.statements(otherwise);
                }
                Match{subject,some,none,..}=>{
                    self.binding(7,"",subject);
                    self.statements(&some.1);
                    self.statements(none);
                }
                MatchArms{subject,outcome,arms,..}=>{
                    self.binding(7,"",subject);
                    if let Some(g)=outcome.as_ref().and_then(|o|o.gate.as_ref()){self.binding(7,"",g);}
                    for a in arms {self.statements(&a.body);}
                }
                Call{args,body,..}=>{
                    for x in args {self.binding(7,"",x);}
                    self.statements(body);
                }
                Refresh{..}|More{..}|Retry{..}=>{}
            }
        }
    }
    fn binding(&mut self,k:u8,name:&str,x:&Expr){
        self.start(k,name,x.span());
        self.expr(x);
        self.end();
    }
    pub fn sounds(c:&Checked<'_>)->Self{
        let mut t=Self::new();
        let r=&c.expanded.root;
        for s in &c.file.sounds {t.leaf(9,&s.source,Span::default());}
        for f in &c.file.fns {t.binding(6,&f.name,&f.body);}
        for b in r.states.iter().chain(&r.derives).chain(&r.provides){t.binding(6,&b.name,&b.expr);}
        for resource in &r.resources {
            for x in &resource.args {t.binding(7,"",x);}
            if let Some(p)=&resource.placeholder{for x in &p.args{t.binding(7,"",x);}}
        }
        for s in &r.sequences {
            t.binding(7,"",&s.tracks);
            for (_,x,_) in &s.options{t.binding(7,"",x);}
        }
        for a in &r.actions {t.statements(&a.body);}
        t.nodes(&r.view);
        t
    }
}
impl Tree{
    pub fn wiring(tag:&str,attrs:&[Attr],children:&[Node],declared:Option<Span>,keyed:bool,root:bool,fresh:bool)->Self{
        let mut t=Self::new();
        let mode=if !fresh {4} else if root {2} else if keyed {3} else {1};
        t.start(mode,tag,Span::default());
        t.attrs(attrs);
        t.nodes(children);
        t.end();
        if let Some(s)=declared{t.leaf(5,"",s);}
        t
    }
    pub fn image(e:Option<&Expr>,fresh:bool)->Self{
        let mut t=Self::new();
        t.start(if fresh {1} else {4},"",Span::default());
        if let Some(e)=e{t.expr(e);}
        t.end();
        t
    }
    pub fn pair(a:&Expr,b:&Expr)->Self{
        let mut t=Self::new();
        t.expr(a);
        t.expr(b);
        t.end();
        t
    }
}

impl Tree {
    // The live count visitor compares the physical coordinates in K. Only
    // oracle capture fills the equivalence-class field used by vector replay.
    pub(super) fn count_row(&mut self,tag:u8,raw:&[u8],ordinal:u32,loan:u32){
        let at=self.pos();
        for v in [0,self.parent,loan,self.extent(raw.len()),ordinal]{
            self.data.extend(v.to_le_bytes());
        }
        self.data.push(tag);
        self.data.extend(raw);
        self.parent=at;
    }
}
