use contract_syntax::{Attr,Expr,Node};
#[derive(Default)]
pub(crate) struct Wire(pub Vec<u8>,pub std::collections::VecDeque<Option<String>>,pub Vec<u32>);
impl Wire {
    pub fn pos(&self)->u32 {self.0.len().try_into().unwrap()}
    pub fn start(&mut self,k:u8,s:&str)->usize {
        let p=self.0.len();
        self.0.extend([0;8]);
        self.0.push(k);
        self.0.extend(s.as_bytes());
        let next=self.pos();
        self.0[p+4..p+8].copy_from_slice(&next.to_le_bytes());
        p
    }
    pub fn end(&mut self,p:usize){
        let end=self.pos();
        self.0[p..p+4].copy_from_slice(&end.to_le_bytes());
    }
    pub fn leaf(&mut self,k:u8,s:&str){let p=self.start(k,s);self.end(p)}
    pub fn name(&self,p:u32)->&str{
        let i=p as usize;
        let end=u32::from_le_bytes(self.0[i+4..i+8].try_into().unwrap());
        std::str::from_utf8(&self.0[i+9..end as usize]).unwrap()
    }
    pub fn expr(&mut self,e:&Expr){
        let number;
        let (k,v)=match e {
            Expr::Str(s,_) => (12,s.as_str()),
            Expr::Ident(s,_) => (13,s.as_str()),
            Expr::Bool(false,_) => (14,""),
            Expr::Bool(true,_) => (15,""),
            Expr::Number(n,_) => {number=n.to_string();(16,number.as_str())},
            Expr::Typed(..) => (17,""),
            Expr::None(_) => (18,""),
            Expr::Ternary(..) => (19,""),
            Expr::Let{..} => (23,""),
            Expr::Match{..} => (24,""),
            Expr::Some(..) => (25,""),
            Expr::Unary(contract_syntax::UnOp::Neg,..)=>(34,""),
            _=>(20,""),
        };
        let p=self.start(k,v);
        for (child,binds) in e.scoped_operands(){
            if binds.is_empty(){self.expr(child)}else{
                let s=self.start(21,"");
                for name in binds.iter(){self.leaf(22,name)}
                self.expr(child);
                self.end(s);
            }
        }
        self.end(p)
    }
    pub fn scope(&mut self,e:&Expr,bound:&[String]){
        let p=self.start(21,"");
        for name in bound {self.leaf(22,name)}
        self.expr(e);
        self.end(p);
    }
    pub fn attrs(&mut self,a:&[Attr]){
        let p=self.start(0,"");
        for attr in a {
            let j=self.start(11,&attr.name);
            self.expr(&attr.value);
            self.end(j);
        }
        self.end(p)
    }
    pub fn element(&mut self,tag:&str,a:&[Attr],c:&[Node]){
        let p=self.start(1,tag);
        self.attrs(a);
        self.leaf(0,"");
        self.nodes(c);
        self.end(p);
    }
    pub fn nodes(&mut self,c:&[Node]){
        let p=self.start(0,"");
        for n in c {self.node(n)}
        self.end(p)
    }
    pub fn roles(&mut self,cx:Option<&crate::cx::LowerCx>,nodes:&[Node]){
        for n in Node::walk(nodes) {
            if matches!(n,Node::Element{..}) {self.1.push_back(crate::grouped::symbol(cx,n).map(str::to_owned));}
        }
    }
    pub fn node(&mut self,n:&Node){
        self.2.push(self.pos());
        let p=match n {
            Node::Element{tag,positional,attrs,..}=>{
                let p=self.start(1,tag);
                self.attrs(attrs);
                let args=self.start(0,"");
                for e in positional {self.expr(e)}
                if let Some(Some(s))=self.1.pop_front(){self.leaf(26,&s)}
                self.end(args);
                p
            }
            Node::When{cond,tag,..}=>{
                let p=self.start(2,&tag.to_string());self.expr(cond);p
            }
            Node::Match{tag,..}=>self.start(3,&tag.to_string()),
            Node::MatchArms{..}=>self.start(4,""),
            Node::Each{..}=>self.start(5,""),
            Node::Let{..}=>self.start(6,""),
            Node::WithStyle{..}=>self.start(7,""),
            Node::Use{..}=>self.start(8,""),
            Node::Section{..}=>self.start(9,""),
            _=>self.start(10,""),
        };
        for list in n.child_lists(){self.nodes(list)}
        self.end(p);
    }
}
impl Wire {
    pub fn expr_tail(&mut self,e:&Expr){
        self.expr(e);self.end(0);
    }
}
impl Wire{
    pub fn label(&mut self,node:&Node,arms:&std::collections::HashSet<(u32,u8)>){
        let p=self.start(0,"");self.node(node);
        let a=self.start(0,"");
        let mut entries:Vec<_>=arms.iter().copied().collect();
        entries.sort_unstable();
        for (tag,arm) in entries {self.leaf(arm,&tag.to_string())}
        self.end(a);self.end(p);
    }
}
impl Wire{
    pub fn animation(&mut self,e:&Expr){
        if let Some(value)=folded(e){self.leaf(32,&value);return}
        match e{
            Expr::Ternary(_,a,b,_) | Expr::Match{some:a,none:b,..}=>{
                let p=self.start(if matches!(e,Expr::Match{..}){24}else{19},"");
                self.animation(a);self.animation(b);self.end(p)
            }
            Expr::Typed(a,..)=>{let p=self.start(17,"");self.animation(a);self.end(p)}
            Expr::None(_)=>self.leaf(18,""),
            _=>self.leaf(20,""),
        }
    }
    pub fn animations(&mut self,attrs:&[Attr],frames:&std::collections::BTreeMap<String,Vec<exact_motion::Property>>)->Vec<u32>{
        let mut ids=vec![];
        let p=self.start(0,"");let a=self.start(0,"");
        for attr in attrs{
            ids.push(self.pos());
            let i=self.start(11,&attr.name);
            if matches!(attr.name.as_str(),"animation"|"animation-name"|"-exact-exit-animation"){self.animation(&attr.value)}
            self.end(i);
        }
        self.end(a);
        let keys=self.start(0,"");
        for (name,props) in frames{
            let i=self.start(0,name);
            for prop in props {self.leaf(*prop as u8,"")}
            self.end(i);
        }
        self.end(keys);self.end(p);
        ids
    }
}
pub(crate) type Conds=Vec<(Expr,contract_syntax::Span,u32)>;
impl Wire{
    pub fn column_expr(&mut self,e:&Expr,conds:&mut Conds,origin:contract_syntax::Span){
        if let Expr::Ternary(c,a,b,span)=e{
            let v=self.start(19,"");
            let id=conds.iter().position(|(expr,at,_)|expr==&**c&&at==span).unwrap_or(conds.len());
            if id==conds.len(){conds.push(((**c).clone(),*span,self.pos()))}
            let key=self.start(match **c{Expr::Bool(true,_)=>15,Expr::Bool(false,_)=>14,_=>20},&id.to_string());
            if *span!=origin{
                let source=conds.iter().position(|(_,at,_)|at==span).unwrap();
                self.leaf(36,&source.to_string());
            }
            self.end(key);
            self.column_expr(a,conds,origin);self.column_expr(b,conds,origin);self.end(v);
        }else{self.expr(e)}
    }
    pub fn column(&mut self,node:&Node,row:&[Attr],class:crate::grouped::ClassRows<'_>)->Conds{
        let mut conds=vec![];
        if let Node::Element{attrs,span,..}=node{
            let p=self.start(1,"");
            for a in [row,attrs.as_slice()]{
                let i=self.start(0,"");let own=class.own(a);
                let expanded=class.expand(&own).ok().flatten().map(|(_,v)|v).unwrap_or_default();
                for attr in expanded.iter().chain(own.iter()){
                    let j=self.start(if attr.written{11}else{33},&attr.name);
                    self.column_expr(&attr.value,&mut conds,*span);self.end(j)
                }
                self.end(i);
            }
            self.end(p)
        }else{self.leaf(10,"")}
        conds
    }
}
