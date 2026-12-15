// Temporary contract-types projection. ct_infer and ct_types_component_scope
// have no implementation in the pinned K workspace. Keep this dependency
// isolated so the visitor consumes only the inferred type of each hole.
use contract_syntax::{Stmt,Node,Expr,TemplatePart,Span};
use contract_types::{infer,Checked,Scope,Ref,Shapes,Ty};
use super::Tree;

struct Typed<'a>{
    tree:Tree,
    shapes:&'a Shapes,
}
impl Typed<'_>{
    fn ty(&self,x:&Expr,s:&Scope)->Ty{infer(x,s,self.shapes).unwrap_or(Ty::Unknown)}
    fn region(&self,s:&Scope,name:&str,x:&Expr)->Scope{
        let mut inner=s.clone();
        let ty=match self.ty(x,s){Ty::Option(t)=>*t,_=>Ty::Unknown};
        inner.push_region(Some((name.into(),Ref::Bound(0),ty)));
        inner
    }
    fn branch(&mut self,cond:&Expr){
        self.tree.start(51,"",cond.span());
        self.tree.expr(cond);
    }
    fn expr(&mut self,e:&Expr,s:&Scope){
        match e {
            Expr::Template(parts,span)=>{
                self.tree.start(53,"",*span);
                for p in parts {
                    match p {
                        TemplatePart::Text(t)=>self.tree.leaf(22,t,*span),
                        TemplatePart::Expr(x)=>{
                            let at=x.span();
                            let key=format!("{:08x}{:08x}{:08x}",at.source_id,at.line,at.col);
                            let k=if matches!(self.ty(x,s),Ty::Number){54}else{55};
                            self.tree.start(k,&key,at);
                            self.expr(x,s);
                            self.tree.end();
                        }
                    }
                }
                self.tree.end();
            }
            Expr::Ternary(cond,a,b,_)=>{
                self.expr(cond,s);
                self.branch(cond);
                self.expr(a,s);
                self.expr(b,s);
                self.tree.end();
            }
            Expr::Let{name,value,body,..}=>{
                self.expr(value,s);
                let mut inner=s.clone();
                inner.push(vec![(name.clone(),Ref::Bound(0),self.ty(value,s))]);
                self.expr(body,&inner);
            }
            Expr::Match{subject,var,some,none,..}=>{
                self.expr(subject,s);
                self.expr(some,&self.region(s,var,subject));
                self.expr(none,s);
            }
            Expr::Arrow{params,body,..}=>{
                let mut inner=s.clone();
                inner.push(params.iter().map(|n|(n.clone(),Ref::Bound(0),Ty::Unknown)).collect());
                self.expr(body,&inner);
            }
            _=>for x in e.operands(){self.expr(x,s);}
        }
    }
    fn nodes(&mut self,nodes:&[Node],s:&Scope){
        for node in nodes{
            match node{
                Node::When{cond,then,otherwise,..}=>{
                    self.expr(cond,s);
                    self.branch(cond);
                    self.nodes(then,s);
                    self.nodes(otherwise,s);
                    self.tree.end();
                }
                Node::Each{var,index,list,body,..}=>{
                    self.expr(list,s);
                    let item=match self.ty(list,s){Ty::List(t)|Ty::BoundedList(t,_)=>*t,_=>Ty::Unknown};
                    let mut inner=s.clone();
                    inner.push_each(var,index.as_deref(),item);
                    self.nodes(body,&inner);
                }
                Node::Match{subject,some,none,..}=>{
                    self.expr(subject,s);
                    self.nodes(&some.1,&self.region(s,&some.0,subject));
                    let mut inner=s.clone();
                    inner.push_region(None);
                    self.nodes(none,&inner);
                }
                Node::MatchArms{..}=>{
                    for x in node.exprs(){self.expr(x,s);}
                    self.tree.start(52,"",node.span());
                    for list in node.child_lists(){self.nodes(list,s);}
                    self.tree.end();
                }
                Node::Let{name,value,body,..}=>{
                    self.expr(value,s);
                    let mut inner=s.clone();
                    inner.push(vec![(name.clone(),Ref::Local(0),self.ty(value,s))]);
                    self.nodes(body,&inner);
                }
                Node::Section{attrs,when,body,..}=>{
                    for a in attrs{self.expr(&a.value,s);}
                    if let Some(w)=when{self.expr(w,s);}
                    self.nodes(body,s);
                }
                _=>{
                    for x in node.exprs(){self.expr(x,s);}
                    for list in node.child_lists(){self.nodes(list,s);}
                }
            }
        }
    }
    fn stmts(&mut self,body:&[Stmt],scope:&Scope){
        let mut s=scope.clone();
        for st in body {
            match st{
                Stmt::Let{name,expr,..}=>{
                    self.expr(expr,&s);
                    s.push(vec![(name.clone(),Ref::Bound(0),self.ty(expr,&s))]);
                }
                Stmt::Assign{expr,..}=>self.expr(expr,&s),
                Stmt::Command{args,..}|Stmt::Send{args,..}=>for x in args{self.expr(x,&s);},
                Stmt::If{cond,then,otherwise,..}=>{
                    self.expr(cond,&s);
                    self.branch(cond);
                    self.stmts(then,&s);
                    self.stmts(otherwise,&s);
                    self.tree.end();
                }
                Stmt::Match{subject,some,none,..}=>{
                    self.expr(subject,&s);
                    self.stmts(&some.1,&self.region(&s,&some.0,subject));
                    self.stmts(none,&s);
                }
                Stmt::MatchArms{subject,outcome,arms,..}=>{
                    self.expr(subject,&s);
                    if let Some(g)=outcome.as_ref().and_then(|o|o.gate.as_ref()){self.expr(g,&s);}
                    self.tree.start(52,"",st.span());
                    for arm in arms{self.stmts(&arm.body,&s);}
                    self.tree.end();
                }
                Stmt::Call{args,body,..}=>{
                    for x in args{self.expr(x,&s);}
                    self.stmts(body,&s);
                }
                Stmt::Refresh{..}|Stmt::More{..}|Stmt::Retry{..}=>{}
            }
        }
    }
}
impl Tree{
    pub fn counts(c:&Checked<'_>)->Tree{
        let mut p=Typed{tree:Self::new(),shapes:&c.types.shapes};
        let root=&c.expanded.root;
        let Some(ct)=c.types.components.first() else{return p.tree};
        let scope=c.types.component_scope(root,ct);
        for f in &c.file.fns{
            let mut inner=Scope::default();
            let params=p.shapes.fns.get(&f.name).map(|(a,_)|a.as_slice()).unwrap_or_default();
            inner.push(f.params.iter().enumerate().map(|(i,a)|(a.name.clone(),Ref::Param(i as u32),params.get(i).cloned().unwrap_or(Ty::Unknown))).collect());
            p.expr(&f.body,&inner);
        }
        for b in root.states.iter().chain(&root.derives){p.expr(&b.expr,&scope);}
        for (i,a) in root.actions.iter().enumerate(){
            let mut inner=scope.clone();
            inner.enter_action();
            let params=ct.actions.get(i).map(Vec::as_slice).unwrap_or_default();
            inner.push(a.params.iter().enumerate().map(|(j,x)|(x.name.clone(),Ref::Param(j as u32),params.get(j).cloned().unwrap_or(Ty::Unknown))).collect());
            p.stmts(&a.body,&inner);
        }
        p.nodes(&root.view,&scope);
        p.tree
    }
}
