pub(crate) fn tag(t: &Ty) -> u32 {
    match t {
        Ty::Enum(_) => 0,
        Ty::Id(..) => 1,
        Ty::TaggedEnum(_) => 2,
        Ty::Number => 3,
        Ty::String => 4,
        Ty::Bool => 5,
        Ty::Unit => 6,
        Ty::Option(_) => 7,
        Ty::List(_) => 8,
        Ty::BoundedList(..) => 9,
        Ty::Record(_) => 10,
        Ty::Action(_) => 11,
        Ty::Unknown => 12,
    }
}
use crate::Ty;

#[derive(Default)]
pub struct Tape {
    pub p: Vec<u32>,
    pub a: String,
}
impl Tape {
    pub fn word(&mut self, s: &str) -> [u32; 2] {
        let at = self.a.len() as u32;
        self.a.push_str(s);
        [at, s.len() as u32]
    }
}
use crate::{ComponentTypes,Types};
use contract_syntax::{Attr,Component,Expr,File,Node,Stmt};
impl Tape{
 pub fn name(&mut self,key:&str){let pair=self.word(key);self.p.extend(pair)}
}
pub fn attr(a:&Attr)->Tape{
 let mut x=Tape::default();
 let form=match a.value{Expr::Str(..)=>0,Expr::Number(..)=>1,Expr::Bool(..)=>2,Expr::None(..)=>3,_=>4};
 x.p.extend([form,crate::is_handler(&a.name,&a.value)as u32,0]);
 for e in a.value.walk(){if let Expr::Ident(key,_)=e{x.name(key);x.p[2]+=1}}
 x
}
pub fn kind(n:&Node)->u32{match n{
 Node::Element{..}=>0,Node::Use{..}=>1,Node::Children{..}=>2,Node::WithStyle{..}=>3,Node::MatchArms{..}=>4,Node::Empty(_)=>5,Node::Section{..}=>6,Node::Slot{..}=>7,Node::Hole(_)=>8,Node::When{..}=>9,Node::Each{..}=>10,Node::Match{..}=>11,Node::Let{..}=>12
}}
fn view<'a>(nodes:&'a [Node],parent:u32,out:&mut Vec<(&'a Node,u32,u32)>){
 for node in nodes{
  let j=out.len();out.push((node,parent,0));
  for list in node.child_lists(){view(list,j as u32+1,out)}
  out[j].2=out.len() as u32;
 }
}
fn statements<'a>(stmts:&'a [Stmt],tags:&mut Vec<u32>,exprs:&mut Vec<&'a Expr>){
 for s in stmts{
  let tag=match s{
   Stmt::Assign{expr,..}=>{exprs.push(expr);0},Stmt::Let{expr,..}=>{exprs.push(expr);1},
   Stmt::If{cond,then,otherwise,..}=>{exprs.push(cond);statements(then,tags,exprs);statements(otherwise,tags,exprs);2},
   Stmt::Match{subject,some,none,..}=>{exprs.push(subject);statements(&some.1,tags,exprs);statements(none,tags,exprs);3},
   Stmt::MatchArms{subject,arms,..}=>{exprs.push(subject);for a in arms{statements(&a.body,tags,exprs)}4},_=>5
  };tags.push(tag)
 }
}
pub fn candidate(file:&File,c:&Component,t:&ComponentTypes,mut eligible:impl FnMut(&Attr)->bool)->Tape{
 let mut x=Tape::default();
 x.p.extend([c.resources.len(),c.mutations.len(),c.tasks.len(),c.sequences.len(),c.tools.len(),c.provides.len(),c.injects.len(),c.params.list.len(),usize::from(!c.anatomy.is_empty()),c.requires.len(),c.properties.len(),c.props.len(),c.actions.len(),0,c.states.len(),c.persist.len(),0,0,0,0,c.view.len(),0,0].map(|n|n as u32));
 for(i,r)in c.props.iter().enumerate(){
  x.name(&r.name);x.p.extend([file.prop_default(&c.name,&r.name).is_some()as u32,t.props.get(i).map_or(13,tag)])
 }
 for (i,v)in t.props.iter().chain(&t.slots).chain(&t.derives).chain(t.actions.iter().flatten()).enumerate(){
  x.p.extend([v.is_complete()as u32,(i<t.props.len() && matches!(v,Ty::Action(None)))as u32]);x.p[13]+=1
 }
 for state in &c.states{x.name(&state.name)}
 for r in &c.persist{x.name(&r.name)}
 for action in &c.actions{for p in &action.params{x.p.push(p.ty.is_some()as u32);x.p[16]+=1}}
 for action in &c.actions{for e in action.effects(){x.name(e.target);x.p[17]+=1}}
 let mut tags=vec![];
 let mut exprs=c.states.iter().chain(&c.derives).map(|b|&b.expr).collect::<Vec<_>>();
 for a in &c.actions{statements(&a.body,&mut tags,&mut exprs)}
 x.p[18]=tags.len()as u32;x.p.extend(tags);
 let mut nodes=vec![];view(&c.view,0,&mut nodes);
 for (node,_,_)in &nodes{exprs.extend(node.exprs())}
 for expr in exprs{for e in expr.walk(){if let Expr::Ident(key,_)|Expr::Call(key,..)=e{x.name(key);x.p[19]+=1}}}
 let start=x.p.len();x.p[21]=nodes.len()as u32;x.p[22]=start as u32;
 x.p.resize(start+8*nodes.len(),0);
 for(i,(node,_,end))in nodes.into_iter().enumerate(){
  let at=start+8*i;x.p[at]=kind(node);x.p[at+3]=end;
  if let Node::Element{tag,positional,attrs,..}=node{
   let key=x.word(tag);x.p[at+1..at+3].copy_from_slice(&key);
   x.p[at+4]=positional.len()as u32;
   x.p[at+5]=positional.first().map_or(0,|e|e.walk().filter(|e|matches!(e,Expr::Ident(..))).count()as u32);
   x.p[at+6]=attrs.len()as u32;x.p[at+7]=x.p.len()as u32;
   for a in attrs{
    x.name(&a.name);x.name(match &a.value{Expr::Str(s,_)=>s,_=>""});x.p.push(eligible(a)as u32)
   }
  }
 }
 x
}
pub fn graph(f:&File,t:&Types)->Tape{
 let mut x=Tape::default();x.p.resize(10+11*f.components.len(),0);
 x.p[0]=f.components.len()as u32;x.p[1]=f.collections().len()as u32;
 if let Some(v)=f.names.vnext(){
  x.p[2..8].copy_from_slice(&[v.chrome.len(),v.refinements.len(),v.asserts.len(),v.assert_scenarios.len(),v.previews.len(),v.holes.len()].map(|n|n as u32));
 }
 for(i,c)in f.components.iter().enumerate(){
  let row=10+11*i;let [off,len]=x.word(&c.name);
  let pp=x.p.len()as u32;for p in &c.props{x.name(&p.name)}
  let mut nodes=vec![];view(&c.view,0,&mut nodes);
  let start=x.p.len();x.p[9]+=nodes.len()as u32;
  x.p[row..row+11].copy_from_slice(&[off,len,t.shapes.route_components.contains(&c.name)as u32,t.components.get(i).is_some()as u32,0,c.slot as u32,c.states.len()as u32,c.props.len()as u32,pp,nodes.len()as u32,start as u32]);
  x.p.resize(start+nodes.len()*8,0);
  for(j,(node,parent,end))in nodes.into_iter().enumerate(){
   let (name,attrs,kids)=match node{
    Node::Use{name,args,children,..}=>(name.as_str(),args.as_slice(),children.len()),
    Node::Element{tag,attrs,children,..}=>(tag.as_str(),attrs.as_slice(),children.len()),
    _=>("",&[][..],0)
   };
   let [a,b]=x.word(name);let at=start+8*j;let ptr=x.p.len()as u32;
   x.p[at..at+8].copy_from_slice(&[kind(node),a,b,parent,end,attrs.len()as u32,ptr,kids as u32]);
   for a in attrs{x.name(&a.name)}
  }
 }
 x
}

use crate::{Scope, Ref, Shapes, TypeError, infer};
use contract_syntax::Span;
pub type Finder=fn(&Expr,&dyn Fn(&str)->bool,&mut dyn FnMut(&str)->bool)->Option<(String,Span)>;
pub fn dependencies(c:&Component,find:Finder)->Tape{
 let mut x=Tape::default();
 x.p.resize(2+c.derives.len()*4,0);
 x.p[0]=c.derives.len()as u32;
 for (i,d)in c.derives.iter().enumerate(){
  let [a,b]=x.word(&d.name);
  let start=x.p[1];
  find(&d.expr,&|_|false,&mut|key|{x.name(key);x.p[1]+=1;false});
  let end=x.p[1];
  x.p[2+4*i..6+4*i].copy_from_slice(&[a,b,start,end]);
 }
 x
}
pub fn strict(c:&Component,scope:&Scope,find:Finder,order:&[usize],reads:&[Vec<usize>],cycles:&[bool],results:&[Result<Ty,TypeError>])->Vec<u32>{
 let n=order.len();
 let mut p=vec![0;1+6*n];p[0]=n as u32;
 for (i,d)in c.derives.iter().enumerate(){
  let tag=results[i].as_ref().map_or(0,|t|1+u32::from(t.is_complete()));
  let start=p.len()as u32;
  find(&d.expr,&|_|false,&mut|key|{
    if let Some((r,t))=scope.lookup(key){p.extend([matches!(r,Ref::Slot(_))as u32,t.is_complete()as u32]);}
    false
  });
  let edges=p.len()as u32;
  p.extend(reads[i].iter().map(|&j|j as u32));
  let end=p.len()as u32;
  p[1+6*i..7+6*i].copy_from_slice(&[order[i]as u32,tag,cycles[i]as u32,start,edges,end]);
 }
 p
}
#[derive(Default)]
pub struct Literals{pub p:Vec<u32>,pub spans:Vec<Span>}
impl Literals{
 pub fn new(e:&Expr,scope:&Scope,sh:&Shapes)->Self{
  let mut x=Self::default();x.project(e,scope,sh);x
 }
 fn project(&mut self,e:&Expr,scope:&Scope,sh:&Shapes){
  let row=self.p.len();
  let typ=infer(e,scope,sh);
  let complete=typ.as_ref().is_ok_and(|t|t.is_complete());
  let form=match e{
   Expr::None(_)=>1,Expr::List(v,_)if v.is_empty()=>2,Expr::Ternary(..)=>3,Expr::Match{..}=>4,Expr::Let{..}=>5,Expr::Arrow{..}=>8,_=>0
  };
  self.p.extend([form,complete as u32,0,1]);self.spans.push(e.span());
  if !complete{
   match e{
    Expr::Match{subject,var,some,none,..}=>{
     if let Ok(Ty::Option(t))=infer(subject,scope,sh){
      let mut inner=scope.clone();inner.push(vec![(var.clone(),Ref::Local(0),*t)]);
      self.project(subject,scope,sh);self.project(some,&inner,sh);self.project(none,scope,sh)
     }else{self.p[row+3]=0}
    }
    Expr::Let{value,body,name,..}=>{
     if let Ok(t)=infer(value,scope,sh){
      let mut inner=scope.clone();inner.push(vec![(name.clone(),Ref::Local(0),t)]);
      self.project(value,scope,sh);self.project(body,&inner,sh)
     }else{self.p[row+3]=0}
    }
    Expr::EnumMatch{subject,outcome,arms,..}=>{
     self.project(subject,scope,sh);
     if let Ok(kind)=crate::match_arms::classify(subject,outcome.as_deref(),scope,sh){
      for arm in arms{
       let mut inner=scope.clone();
       let locals=crate::match_arms::arm_bindings_lenient(&kind,&arm.pattern,sh).into_iter().map(|(b,t)|(b,Ref::Local(0),t)).collect::<Vec<_>>();
       if !locals.is_empty(){inner.push(locals)}
       self.project(&arm.body,&inner,sh)
      }
     }
    }
    Expr::Call(name,args,_)=>{
     for arg in args{
      if matches!(arg,Expr::Arrow{..}){
       let Some(Ok(Ty::List(t)|Ty::BoundedList(t,_)))=args.first().map(|a|infer(a,scope,sh))else{break};
       let Ok((body,inner))=crate::lists::callback(name,arg,*t,scope)else{break};
       self.project(body,&inner,sh)
      }else{self.project(arg,scope,sh)}
     }
    }
    _=>for child in e.operands(){self.project(child,scope,sh)}
   }
  }
  self.p[row+2]=self.p.len()as u32
 }
}
pub fn reference(r:Ref)->(u32,u32){
 match r{
  Ref::Slot(i)=>(0,i),Ref::Derive(i)=>(1,i),Ref::Resource(i)=>(2,i),Ref::Mutation(i)=>(3,i),
  Ref::Action(i)=>(4,i),Ref::Prop(i)=>(5,i),Ref::Param(i)=>(6,i),Ref::Item(i)=>(7,i),
  Ref::Index(i)=>(8,i),Ref::Bound(i)=>(9,i),Ref::Local(i)=>(10,i)
 }
}
pub fn action_form<'a>(p:&mut Vec<u32>,mut value:&'a Expr)->Option<&'a str>{
 loop{
  match value{
   Expr::Typed(inner,..)=>{p.push(0);value=inner},
   Expr::Ident(key,..)=>{p.push(1);return Some(key)}
   Expr::Call(key,..)=>{p.push(2);return Some(key)}
   Expr::Ternary(..)=>{p.push(3);return None}
   _=>{p.push(4);return None}
  }
 }
}
pub fn binding(value:&Expr,computed:bool,provided:bool)->Vec<u32>{
 let mut p=vec![computed as u32,provided as u32];
 action_form(&mut p,value);p
}
pub fn computed<'a>(value:&'a Expr,scope:&Scope,file:&File)->(Tape,&'a str){
 let mut x=Tape::default();
 x.p.extend([0,file.components.len()as u32,11,13]);
 for c in &file.components{x.name(&c.name)}
 let key=action_form(&mut x.p,value);
 if let Some((r,t))=key.and_then(|key|scope.lookup(key)){
  x.p[2]=reference(r).0;x.p[3]=tag(t)
 }
 (x,key.unwrap_or(""))
}
pub fn resolved(rows:&[(&contract_syntax::Binding,Expr)])->Tape{
 let mut x=Tape::default();x.p.extend([1,rows.len()as u32]);
 for (d,_)in rows{x.name(&d.name)}
 x
}
pub fn provisional(c:&Component,routes:bool,scope:&Scope)->Vec<u32>{
 let mut p=vec![0,c.props.len()as u32,c.injects.len()as u32,c.states.len()as u32,c.derives.len()as u32,routes as u32];
 p.resize(6+c.derives.len(),0);
 for(i,d)in c.derives.iter().enumerate(){
  crate::component::first_free(&d.expr,&|_|false,&mut|name|{
   if let Some((r,_))=scope.lookup(name){
    let (kind,j)=reference(r);p.extend([kind,j,i as u32])
   }
   false
  });
 }
 p
}
pub fn uses(file:&File,types:Option<&Types>,args:&[Attr],actions:bool)->Tape{
 let mut x=Tape::default();
 x.p.extend([types.is_some()as u32,actions as u32,file.components.len()as u32,args.len()as u32]);
 for arg in args{x.name(&arg.name)}
 let first=x.p.len();x.p.resize(first+4*file.components.len(),0);
 for(i,c)in file.components.iter().enumerate(){
  let [a,b]=x.word(&c.name);let off=x.p.len()as u32;
  x.p[first+4*i..first+4*i+4].copy_from_slice(&[a,b,c.props.len()as u32,off]);
  for(j,prop)in c.props.iter().enumerate(){
   x.name(&prop.name);
   x.p.push(types.and_then(|t|t.components.get(i)).and_then(|t|t.props.get(j)).map_or(13,tag));
   x.p.push(file.prop_default(&c.name,&prop.name).is_some()as u32)
  }
 }
 x
}
pub fn precedence(file:&File,mode:u32,errors:&[TypeError],fault:bool,independent:usize,explained:&[Span])->Tape{
 let mut x=Tape::default();
 x.p.extend([mode,fault as u32,independent as u32,file.components.len()as u32]);
 for c in &file.components{x.p.extend([c.span.source_id,c.span.line])}
 for e in errors{
  x.name(if mode==0{&e.message}else{e.id});
  x.p.extend([e.span.source_id,e.span.line,explained.contains(&e.span)as u32])
 }
 x
}
use crate::match_arms::{self,MatchKind};
pub struct View{
 pub p:[u32;5],
 pub ty:Ty,
 pub class:MatchKind,
 pub fault:Option<TypeError>,
 pub span:Span,
}
pub fn view_input(n:&Node,scope:&Scope,sh:&Shapes,refine:bool)->View{
 let mut class=MatchKind::Unknown;
 let mut span=n.span();
 let result=match n{
  Node::Each{list:e,..}|Node::Match{subject:e,..}|Node::Let{value:e,..}=>{span=e.span();infer(e,scope,sh)}
  Node::MatchArms{subject,outcome,..}=>match_arms::classify(subject,outcome.as_deref(),scope,sh).map(|k|{class=k;Ty::Unknown}),
  _=>Ok(Ty::Unknown)
 };
 let (ty,fault)=match result{Ok(t)=>(t,None),Err(e)=>(Ty::Unknown,Some(e))};
 View{p:[kind(n),refine as u32,tag(&ty),fault.is_some()as u32,n.child_lists().count()as u32],ty,class,fault,span}
}
