use contract_syntax::{Expr,Node,Span,TemplatePart};
#[derive(Default)]
pub(super) struct Tree {
    pub(super) w: Vec<u32>,
    pub(super) t: Vec<u8>,
    pub(super) spans: Vec<Span>,
    parent: u32,
}
impl Tree {
    pub(super) fn new() -> Self {
        Self {w:vec![0;12],spans:vec![Span::default()],..Self::default()}
    }
    fn begin(&mut self,k:u32,s:&str,span:Span){
        let i=u32::try_from(self.w.len()).unwrap();
        let start=u32::try_from(self.t.len()).unwrap();
        self.t.extend(s.as_bytes());
        self.w.extend([k,0,self.parent,start,u32::try_from(s.len()).unwrap(),0,0,span.source_id,span.line,span.col,span.end_col,i/12]);
        self.spans.push(span);
        self.parent=i;
    }
    fn end(&mut self){
        let i=self.parent as usize;
        self.w[i+1]=u32::try_from(self.w.len()).unwrap();
        self.parent=self.w[i+2];
    }
    fn leaf(&mut self,k:u32,s:&str){
        self.begin(k,s,Span::default());
        self.end();
    }
    pub(super) fn expr(&mut self,e:&Expr){
        let detail;
        let (k,s):(_, &str)=match e{
            Expr::Str(s,_) => (30,s),
            Expr::Ident(s,_) => (31,s),
            Expr::Number(..) => (32,""),
            Expr::Bool(b,_) => (33,if *b {"true"} else {"false"}),
            Expr::None(_) => (34,""),
            Expr::Member(_,s,_) => (35,s),
            Expr::Call(s,..) => (36,s),
            Expr::List(..) => (37,""),
            Expr::Some(..) => (38,""),
            Expr::Unary(op,..) => {detail=format!("{op:?}"); (39,&detail)},
            Expr::Binary(op,..) => {detail=format!("{op:?}"); (40,&detail)},
            Expr::Ternary(..) => (41,""),
            Expr::Template(..) => (42,""),
            Expr::NamedArg(s,..) => (43,s),
            Expr::Typed(_,ty,_) => {detail=format!("{ty:?}"); (44,&detail)},
            Expr::Let{name,..} => (45,name),
            _ => {detail=format!("{:?}",std::mem::discriminant(e));(46,&detail)}
        };
        self.begin(k,s,e.span());
        if let Expr::Number(n,_) = e {
            self.w[self.parent as usize+5]=n.to_bits() as u32;
            self.w[self.parent as usize+6]=(n.to_bits()>>32) as u32;
        }
        if let Expr::Template(parts,_) = e {
            for p in parts {
                match p {
                    TemplatePart::Text(s)=>self.leaf(47,s),
                    TemplatePart::Expr(x)=>self.expr(x),
                }
            }
        } else {
            for (x,binds) in e.scoped_operands(){
                for b in binds.iter(){ self.leaf(48,b); }
                self.expr(x);
            }
        }
        self.end();
    }
    fn attrs(&mut self,attrs:&[contract_syntax::Attr]){
        for a in attrs{
            self.begin(20,&a.name,a.span);
            self.expr(&a.value);
            self.end();
        }
    }
    pub(super) fn nodes(&mut self,ns:&[Node]){
        for n in ns {self.node(n)}
    }
    pub(super) fn node(&mut self,n:&Node){
        let (k,s):(_, &str)=match n{
            Node::Element{tag,..}=>(1,tag),
            Node::When{..}=>(2,""),
            Node::Match{..}=>(3,""),
            Node::Each{var,..}=>(4,var),
            Node::Use{name,..}=>(5,name),
            Node::Children{..}=>(6,""),
            Node::Empty(_)=>(7,""),
            Node::Let{..}=>(8,""),
            Node::WithStyle{..}=>(9,""),
            Node::MatchArms{..}=>(10,""),
            Node::Section{..}=>(11,""),
            _=>(12,"")
        };
        self.begin(k,s,n.span());
        match n{
            Node::Element{attrs,positional,..}=>{
                self.attrs(attrs);
                for x in positional{self.expr(x)}
            }
            Node::Use{args,..}=>self.attrs(args),
            Node::When{cond,..}=>self.expr(cond),
            Node::Each{list,..}=>self.expr(list),
            Node::Match{subject,..}=>self.expr(subject),
            _=>{}
        }
        for (ns,binds) in n.scoped_child_lists(){
            self.begin(15,"",Span::default());
            self.w[self.parent as usize+5]=u32::from(!binds.is_empty());
            self.nodes(ns);
            self.end();
        }
        self.end();
    }
}
