// Submit syntax occurrences in preorder. The K planner chooses which
// contract-types calls to make, including the lifetime of every frame.
use super::Tree;
use contract_syntax::{Expr,Node,Span,Stmt,TemplatePart,BinOp,UnOp};
use contract_types::Checked;

#[derive(Clone,Copy)]
enum Input<'a> {
    None, Expr(&'a Expr), Node(&'a Node), Stmt(&'a Stmt), Index(usize)
}
struct Projection<'a,const CAPTURE:bool>{
    ordinal:u32,
    rows:Vec<u32>,
    cells:Vec<u64>,
    sites:Vec<u32>,
    tree:Tree,
    loans:Vec<Input<'a>>,
}
fn position<const CAPTURE:bool>(s:Span)->[u8;16]{
    let mut key=[0;16];
    if !CAPTURE{return key}
    for (dst,n) in key.chunks_exact_mut(4).zip([s.source_id,s.line,s.col,s.end_col]){
        dst.copy_from_slice(&n.to_be_bytes());
    }
    key
}
impl<'a,const CAPTURE:bool> Projection<'a,CAPTURE>{
    fn start(&mut self,tag:u8,data:&[u8],span:Span,input:Input<'a>){
        // Only contract-types arguments need native references. The
        // loan index is independent of K's preorder occurrence ID.
        let loan=if matches!(tag,54|58..=63|65..=67){
            let id=u32::try_from(self.loans.len()).unwrap();
            self.loans.push(input);
            id
        }else{0};
        // Only the independent oracle assigns a coordinate class to
        // every row. Live publication resolves a hole by its loan.
        if CAPTURE || loan!=0 { self.tree.sites.push(span); }
        if !CAPTURE && matches!(tag,53|54|56){
            let node=u32::try_from(self.rows.len()/4).unwrap();
            let start=u32::try_from(self.cells.len()).unwrap();
            self.rows.extend([2,0,start,start+5]);
            self.cells.extend([span.line,span.col,span.end_col,span.source_id,0].map(u64::from));
            if tag==56{
                let Input::Expr(Expr::Number(value,_))=input else{unreachable!()};
                self.rows.extend([58,0,start+5,start+7]);
                self.cells.extend([value.to_bits(),u64::from(node)]);
                self.sites.push(node+1);
            }else{self.sites.push(node);}
        }
        self.tree.count_row(tag,data,self.ordinal,loan);
        self.ordinal=self.ordinal.checked_add(1).unwrap();
    }
    fn expr(&mut self,x:&'a Expr){
        let bits;
        let (kind,payload):(u8,&[u8])=match x{
            Expr::Number(n,_)=>{bits=if CAPTURE{n.to_bits().to_le_bytes()}else{[0;8]};(56,&bits)}
            Expr::Template(parts,s)=>{
                self.start(53,&position::<CAPTURE>(*s),*s,Input::Expr(x));
                for part in parts{
                    match part{
                        TemplatePart::Text(t)=>self.start(22,t.as_bytes(),*s,Input::None),
                        TemplatePart::Expr(v)=>{
                            let mut data=[0;17];
                            data[..16].copy_from_slice(&position::<CAPTURE>(v.span()));
                            self.start(54,&data,v.span(),Input::Expr(v));
                            self.expr(v);
                        }
                    }
                    self.tree.end();
                }
                self.tree.end();
                return
            }
            Expr::Str(..)=>(20,&[]), Expr::Bool(..)=>(29,&[]),
            Expr::Typed(..)=>(41,&[]), Expr::Unary(UnOp::Not,..)=>(34,&[]),
            Expr::Binary(op,..)=>(match op{
                BinOp::Eq=>80,BinOp::Ne=>81,BinOp::Lt=>82,BinOp::Le=>83,
                BinOp::Gt=>84,BinOp::Ge=>85,BinOp::And=>86,BinOp::Or=>87,_=>70,
            },&[]),
            Expr::Ternary(..)=>(51,&[]), Expr::Match{..}=>(63,&[]),
            Expr::Let{..}=>(59,&[]), Expr::Arrow{..}=>(65,&[]), _=>(70,&[])
        };
        self.start(kind,payload,x.span(),Input::Expr(x));
        for child in x.operands(){ self.expr(child); }
        self.tree.end();
    }
    fn nodes(&mut self,list:&'a [Node]){
        self.start(64,&[],Span::default(),Input::None);
        for n in list{
            let tag=match n{
                Node::When{..}=>51, Node::MatchArms{..}=>52, Node::Let{..}=>58,
                Node::Each{..}=>61, Node::Match{..}=>62, _=>71,
            };
            self.start(tag,&[],n.span(),Input::Node(n));
            if let Node::Section{attrs,when,..}=n{
                for a in attrs{self.expr(&a.value);}
                if let Some(w)=when{self.expr(w);}
            }else{
                for x in n.exprs(){self.expr(x);}
            }
            for children in n.child_lists(){self.nodes(children);}
            self.tree.end();
        }
        self.tree.end();
    }
    fn stmts(&mut self,list:&'a [Stmt]){
        self.start(64,&[],Span::default(),Input::None);
        for s in list{
            let tag=match s{
                Stmt::If{..}=>51, Stmt::MatchArms{..}=>52, Stmt::Match{..}=>63,
                Stmt::Let{..}=>60,_=>72
            };
            self.start(tag,&[],s.span(),Input::Stmt(s));
            match s{
                Stmt::Let{expr,..}|Stmt::Assign{expr,..}=>self.expr(expr),
                Stmt::Command{args,..}|Stmt::Send{args,..}=>for x in args{self.expr(x);},
                Stmt::If{cond,then,otherwise,..}=>{
                    self.expr(cond);self.stmts(then);self.stmts(otherwise);
                }
                Stmt::Match{subject,some,none,..}=>{
                    self.expr(subject);self.stmts(&some.1);self.stmts(none);
                }
                Stmt::MatchArms{subject,outcome,arms,..}=>{
                    self.expr(subject);
                    if let Some(g)=outcome.as_ref().and_then(|o|o.gate.as_ref()){self.expr(g);}
                    for a in arms{self.stmts(&a.body);}
                }
                Stmt::Call{args,body,..}=>{for x in args{self.expr(x);}self.stmts(body);}
                Stmt::Refresh{..}|Stmt::More{..}|Stmt::Retry{..}=>{}
            }
            self.tree.end();
        }
        self.tree.end();
    }
    fn new(c:&'a Checked<'_>)->Self{
        let mut p=Self{ordinal:1,rows:vec![],cells:vec![],sites:vec![],tree:Tree::new(),loans:vec![Input::None]};
        if !c.types.components.is_empty(){
            let root=&c.expanded.root;
            for (i,f) in c.file.fns.iter().enumerate(){
                p.start(66,&[],f.body.span(),Input::Index(i));p.expr(&f.body);p.tree.end();
            }
            for b in root.states.iter().chain(&root.derives){p.expr(&b.expr);}
            for (i,a) in root.actions.iter().enumerate(){
                p.start(67,&[],a.span,Input::Index(i));p.stmts(&a.body);p.tree.end();
            }
            p.nodes(&root.view);
        }
        p.tree.end();
        p
    }
}
