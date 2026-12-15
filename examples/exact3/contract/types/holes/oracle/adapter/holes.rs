use crate::{
    ho::{k, text},
    ho_input as io, infer, payload, Ref, Scope, Sink, Ty, TypeError, Types,
};
use contract_syntax::ast::vnext::{MatchPattern, OutcomeSubject};
use contract_syntax::{BinOp, Component, Expr, File, Node, Span, Stmt, TemplatePart, UnOp};

/// Structured metadata attached to a typed hole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoleInfo {
    pub context: String,
    pub expected: String,
    pub in_scope: Vec<(String, String)>,
    pub candidates: Vec<String>,
}

impl HoleInfo {
    pub fn format_message(&self) -> String {
        let t = io::message(&self.candidates, &self.in_scope);
        text(
            k::ct_holes_format,
            &t.p,
            &self.context,
            &self.expected,
            &t.a,
            "",
        )
        .1
    }
    pub fn from_message(msg: &str) -> Option<Self> {
        let (code, v) = crate::ho::ask(k::ct_holes_parse, &[], msg.as_bytes(), "", "", &[]);
        if code == 0 {
            return None;
        }
        let mut s = v.as_slice();
        fn field(s: &mut &[u8]) -> String {
            let n = u32::from_le_bytes(s[..4].try_into().unwrap()) as usize;
            let result = String::from_utf8(s[4..4 + n].to_vec()).unwrap();
            *s = &s[4 + n..];
            result
        }
        let context = field(&mut s);
        let expected = field(&mut s);
        let mut candidates = vec![];
        while !s.starts_with(&[255; 4]) {
            candidates.push(field(&mut s))
        }
        s = &s[4..];
        let mut in_scope = vec![];
        while !s.is_empty() {
            in_scope.push((field(&mut s), field(&mut s)))
        }
        Some(Self {
            context,
            expected,
            in_scope,
            candidates,
        })
    }
}

#[derive(Clone, Debug)]
pub(crate) enum Expected {
    Any,
    Ty(Ty),
    ViewNode,
    StyleValue,
    NumericOrString,
    ListOf,
    OptionOf,
    ActionFor {
        event: String,
        control: Option<String>,
    },
}
include!("view.rs");
impl Expected {
    fn classify(&self) -> (u32, String) {
        let t = self.goal().description();
        text(k::ct_holes_describe, &t.p, &t.a, "", "", "")
    }
    fn describe(&self) -> String {
        self.classify().1
    }
    fn concrete_ty(&self) -> Option<&Ty> {
        if self.classify().0 == 0 {
            return None;
        }
        match self {
            Self::Ty(t) => Some(t),
            _ => unreachable!(),
        }
    }
}
fn collect_scope_and_candidates(s: &Scope, e: &Expected) -> (Vec<(String, String)>, Vec<String>) {
    let (t, rows) = e.goal().scope(s);
    let out = crate::ho::ask(k::ct_holes_scope, &t.p, t.a.as_bytes(), "", "", &[]).1;
    let mut visible = vec![];
    let mut candidates = vec![];
    for row in out.chunks_exact(8) {
        let (name, _, ty) = rows[u32::from_le_bytes(row[..4].try_into().unwrap()) as usize];
        visible.push((name.clone(), ty.to_string()));
        if row[4] != 0 {
            candidates.push(name.clone())
        }
    }
    (visible, candidates)
}

pub(crate) fn collect_and_report(f:&File,types:&Types,ex:&contract_syntax::Expanded,requested:&[Span],sink:&mut Sink){
    let mut visited:Vec<_>=sink.holes.iter().map(|(&s,x)|(s,x.clone())).collect();
    if !requested.is_empty(){
        HoleWalker{file:f,types,holes:&mut visited}.walk(ex);
    }
    let sites:Vec<_>=visited.iter().map(|r|r.0).collect();
    let tape=io::publication(&sites,requested);
    let out=crate::ho::ask(k::ct_holes_publish,&tape,&[],"","",&[]).1;
    if out.is_empty(){return}
    let mut known=vec![];
    for bytes in out.chunks_exact(4){
        let i=u32::from_le_bytes(bytes.try_into().unwrap()) as usize;
        let (site,info)=if let Some(row)=visited.get(i){
            row.clone()
        }else{
            (requested[i-visited.len()],HoleInfo{context:"expression".into(),expected:Expected::Any.describe(),in_scope:vec![],candidates:vec![]})
        };
        known.push(site);
        sink.holes.insert(site,info);
    }
    let mut declarations=vec![];
    for c in f.components.iter().chain([&ex.root]){
        for s in &c.states{declarations.push((s.span,&s.expr))}
        for d in &c.derives{declarations.push((d.span,&d.expr))}
    }
    sink.errors.retain(|error|{
        let t=io::suppression(error.id,error.span,requested,&known,&declarations);
        crate::ho::ask(k::ct_holes_suppress,&t.p,t.a.as_bytes(),"","",&[]).0==0
    });
    for span in known{
        sink.push(TypeError{id:"type-hole",message:sink.holes[&span].format_message(),span})
    }
}
struct HoleWalker<'a,'b>{
    file:&'a File, types:&'a Types, holes:&'b mut Vec<(Span,HoleInfo)>,
}
impl HoleWalker<'_, '_>{
 fn record(&mut self,span:Span,expected:&Expected,context:&str,scope:&Scope){
    let (in_scope,candidates)=collect_scope_and_candidates(scope,expected);
    self.holes.push((span,HoleInfo{context:context.into(),expected:expected.describe(),in_scope,candidates}))
 }
}

fn scope_with(s:&Scope,name:&str,r:Ref,t:Ty)->Scope{
 let mut inner=s.clone();
 inner.push(vec![(name.into(),r,t)]);
 inner
}
fn elem(ty:&Ty)->Ty{
 match ty{Ty::List(t)|Ty::BoundedList(t,_)|Ty::Option(t)=>(**t).clone(),_=>Ty::Unknown}
}
fn fixed(code:u32)->Expected{
 match code{
  0=>Expected::Any,1=>Expected::Ty(Ty::Number),2=>Expected::Ty(Ty::Bool),
  3=>Expected::Ty(Ty::String),4=>Expected::NumericOrString,5=>Expected::ListOf,
  6=>Expected::OptionOf,7=>Expected::StyleValue,_=>unreachable!()
 }
}
fn choose(op:u32,parent:&Expected,other:&[Ty])->Expected{
 let inherited=parent.concrete_ty();
 let mut p=vec![op,inherited.map(io::tag).unwrap_or(12)];
 p.extend(other.iter().map(io::tag));
 let code=crate::ho::ask(k::ct_holes_expect,&p,&[],"","",&[]).0;
 match code{
  8=>parent.clone(),
  9=>Expected::Ty(elem(inherited.unwrap())),
  10..=>Expected::Ty(other[code as usize-10].clone()),
  _=>fixed(code)
 }
}
impl HoleWalker<'_, '_>{
 fn attr_expected(&self,tag:&str,name:&str)->Expected{
    let mut p=[payload::HANDLERS.contains(&name) as u32,0];
    let mut op=text(k::ct_holes_attr,&p,tag,name,"","").0;
    if op!=7 && name!="style"{
        p[1]=self.types.shapes.style_attr.is_some_and(|cb|cb(name)) as u32;
        if p[1]!=0{op=text(k::ct_holes_attr,&p,tag,name,"","").0}
    }
    match op{7=>Expected::ActionFor{event:name.into(),control:Some(tag.into())},3=>Expected::StyleValue,5=>fixed(2),4=>fixed(3),1=>fixed(1),_=>unreachable!()}
 }
 fn infer(&self,x:&Expr,s:&Scope)->Ty{
    if matches!(x,Expr::Hole(_)){return Ty::Unknown}
    infer(x,s,&self.types.shapes).unwrap_or(Ty::Unknown)
 }
 fn call(&mut self,expr:bool,name:&str,args:&[Expr],parent:&Expected,s:&Scope,c:Option<&Component>){
    let shapes=&self.types.shapes;
    let fields=shapes.map.get(name);
    let function=shapes.fns.get(name);
    let action=match s.lookup(name){
      Some((_,Ty::Action(Some(v))))=>Some(v),
      _=>c.and_then(|owner|{
          let ci=self.file.components.iter().position(|x|x.name==owner.name)?;
          let ai=owner.actions.iter().position(|a|a.name==name)?;
          self.types.components.get(ci)?.actions.get(ai)
      })
    };
    let named=args.iter().any(|a|matches!(a,Expr::NamedArg(..)));
    let outer=parent.concrete_ty();
    for (i,x) in args.iter().enumerate(){
        let label=if let Expr::NamedArg(key,..)=x{Some(key)}else{None};
        let field=fields.and_then(|v|if named{v.iter().find(|(k,_)|Some(k)==label)}else{v.get(i)});
        let key=label.map(String::as_str).or_else(||field.map(|r|r.0.as_str())).unwrap_or("arg");
        let candidate=if expr&&fields.is_some(){field.map(|r|&r.1)}
        else if expr&&function.is_some(){function.and_then(|r|r.0.get(i))}
        else{action.and_then(|v|v.get(i))};
        let other=if name=="includes"&&args.len()==2{self.infer(&args[1-i],s)}else{Ty::Unknown};
        let p=[expr as u32,fields.is_some()as u32,function.is_some()as u32,named as u32,label.is_some()as u32,
        i as u32,args.len()as u32,matches!(x,Expr::Arrow{..})as u32,outer.map(io::tag).unwrap_or(12),io::tag(&other),
        candidate.map(io::tag).unwrap_or(12),field.is_some()as u32,matches!(x,Expr::Call(m,..) if m=="map")as u32];
        let (code,ctx)=text(k::ct_holes_call,&p,name,key,"","");
        let want=match code&15{
            9=>Expected::Ty(elem(outer.unwrap())),
            10=>Expected::Ty(candidate.unwrap().clone()),
            11=>Expected::Ty(Ty::Record(name.into())),
            12=>Expected::Ty(Ty::List(Box::new(other))),
            13=>Expected::Ty(elem(&other)),
            op=>fixed(op)
        };
        if code&16!=0{
            let Expr::Arrow{params,body,..}=x else{unreachable!()};
            let mut sc=s.clone();
            if let Some(n)=params.first(){
                let t=self.infer(&args[0],s);
                let value=match t{Ty::List(v)|Ty::BoundedList(v,_)=>*v,_=>Ty::Unknown};
                sc=scope_with(&sc,n,Ref::Item(0),value)
            }
            if let Some(n)=params.get(1){sc=scope_with(&sc,n,Ref::Index(0),Ty::Number)}
            self.check_expr(body,&want,&ctx,&sc,c)
        }else{self.check_expr(x,&want,&ctx,s,c)}
    }
 }
}
impl HoleWalker<'_, '_>{
 fn bind_match_arm_scope(&self,s:&Scope,subject:Option<&Ty>,outcome:Option<&OutcomeSubject>,pattern:&MatchPattern)->Scope{
    let MatchPattern::Variant{variant,bindings,..}=pattern else{return s.clone()};
    let fields=if let Some(Ty::TaggedEnum(key))=subject{
        self.types.shapes.tagged_enums.get(key).and_then(|v|v.iter().find(|r|r.0==*variant)).map(|r|r.1.as_slice()).unwrap_or_default()
    }else{&[]};
    let mut inner=s.clone();
    for (i,name) in bindings.iter().enumerate(){
        let p=[outcome.is_some()as u32,i as u32,subject.is_some()as u32,fields.len()as u32];
        let ty=match text(k::ct_holes_bind,&p,variant,name,"","").0{
            0=>continue,1=>subject.unwrap().clone(),2=>Ty::Record("Failure".into()),3=>Ty::Unknown,4=>fields[i].1.clone(),_=>unreachable!()
        };
        inner=scope_with(&inner,name,Ref::Bound(0),ty);
    }
    inner
 }
}
