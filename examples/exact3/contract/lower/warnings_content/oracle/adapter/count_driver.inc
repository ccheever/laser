// The checked provider still accepts native Expr, Scope and Shapes.
// Its scope argument is rebuilt from the snapshot selected by K.
use contract_types::{Ref,Scope,Ty,infer};
use super::api;
const NONE:u32=u32::MAX;

#[derive(Default)]
struct Loans {
    spellings:Vec<String>,
    native:Vec<Ty>,
    types:Vec<u32>,
    edges:Vec<u32>,
}
impl Loans {
    fn name(&mut self,s:&str)->u32{
        let index=self.spellings.iter().position(|x|x==s).unwrap_or_else(||{
            self.spellings.push(s.into());
            self.spellings.len()-1
        });
        u32::try_from(index).unwrap()
    }
    fn ty(&mut self,t:&Ty)->u32{
        let mut items=vec![];
        let (tag,first,aux)=match t{
            Ty::Enum(v)=>{items=v.iter().map(|n|self.name(n)).collect();(0,0,0)}
            Ty::Id(n,c)=>(1,self.name(n),u32::from(matches!(c,contract_syntax::IdCarrier::Number))),
            Ty::TaggedEnum(n)=>(2,self.name(n),0),
            Ty::Number=>(3,0,0),Ty::String=>(4,0,0),Ty::Bool=>(5,0,0),Ty::Unit=>(6,0,0),
            Ty::Option(v)=>(7,self.ty(v),0),Ty::List(v)=>(8,self.ty(v),0),
            Ty::BoundedList(v,n)=>(9,self.ty(v),*n),Ty::Record(n)=>(10,self.name(n),0),
            Ty::Action(None)=>(11,NONE,0),
            Ty::Action(Some(args))=>{items=args.iter().map(|a|self.ty(a)).collect();(11,0,0)}
            Ty::Unknown=>(12,0,0)
        };
        self.types.resize(3+4*(self.native.len()+1),0);
        self.edges.resize(self.types[2] as usize+items.len(),0);
        let id=api::cl_warnings_count_type(&mut self.types,&mut self.edges,tag,first,aux,&items).unwrap();
        assert!(id as usize<=self.native.len());
        if id as usize==self.native.len(){self.native.push(t.clone());}
        id
    }
    fn params(&mut self,pairs:&mut Vec<u32>,params:&[contract_syntax::Param],args:&[Ty]){
        for (i,p) in params.iter().enumerate(){
            pairs.extend([self.name(&p.name),args.get(i).map(|t|self.ty(t)).unwrap_or(NONE)]);
        }
    }
    fn scope(&self,c:&Checked<'_>,mut id:u32,action:bool,scopes:&[u32],bindings:&[u32])->Scope{
        let mut path=vec![];
        while id>1{
            let at=3+4*id as usize;
            let parent=scopes[at];
            assert!(parent<id);
            let start=4*scopes[at+2] as usize;
            path.push((scopes[at+1],&bindings[start..start+4*scopes[at+3] as usize]));
            id=parent;
        }
        let mut scope=if id==0{Scope::default()}else{
            c.types.component_scope(&c.expanded.root,&c.types.components[0])
        };
        if action{scope.enter_action();}
        for (kind,rows) in path.into_iter().rev(){
            let name=|i:u32|self.spellings[i as usize].as_str();
            let ty=|i:u32|self.native[i as usize].clone();
            let binding=|r:&[u32]|{
                let reference=match r[1]{
                    6=>Ref::Param(r[2]),9=>Ref::Bound(r[2]),10=>Ref::Local(r[2]),
                    _=>panic!("invalid binding kind")
                };
                (name(r[0]).to_owned(),reference,ty(r[3]))
            };
            match (kind,rows){
                (0,_)=>scope.push(rows.chunks_exact(4).map(binding).collect()),
                (1,[item,7,_,t])=>scope.push_each(name(*item),None,ty(*t)),
                (1,[item,7,_,t,index,8,_,1])=>scope.push_each(name(*item),Some(name(*index)),ty(*t)),
                (1,[])=>scope.push_region(None),
                (1,[_,9,_,_])=>scope.push_region(Some(binding(rows))),
                _=>panic!("invalid checked scope")
            }
        }
        scope
    }
}

impl Tree{
    pub fn counts(c:&Checked<'_>)->Tree{
        let Projection{mut tree,loans,ordinal,rows,cells,sites}=Projection::<false>::new(c);
        assert!(api::cl_warnings_count_sites(&mut tree.data,&rows,&cells,&sites,
            &[],&[],&[],&[],NONE,&mut [],&mut [],&mut []).unwrap());
        let mut commands=vec![0;(ordinal as usize).checked_mul(6).unwrap()+2];
        let size=api::cl_warnings_count_plan(&tree.data,&mut commands).unwrap() as usize;
        assert!(size>=2 && size<=commands.len() && size%2==0);
        assert_eq!(&commands[size-2..size],&[0,0]);
        let root=&c.expanded.root;
        let shapes=&c.types.shapes;
        let mut store=Loans::default();
        assert_eq!(store.ty(&Ty::Unknown),0);
        assert_eq!(store.ty(&Ty::Number),1);
        let mut pairs=vec![];
        let mut events=vec![];
        let mut expressions=vec![];
        for cmd in commands[..size].chunks_exact(2){
            let p=cmd[1] as usize;
            let loan=u32::from_le_bytes(tree.data[p+8..p+12].try_into().unwrap()) as usize;
            let first=pairs.len();
            let expr:Option<&Expr>=match (cmd[0],loans[loan]){
                (0..=4,_)=>None,
                (54,Input::Expr(x))=>Some(x),
                (58,Input::Node(Node::Let{name,value,..}))=>{
                    pairs.extend([store.name(name),NONE]);Some(value)
                }
                (59,Input::Expr(Expr::Let{name,value,..}))=>{
                    pairs.extend([store.name(name),NONE]);Some(value)
                }
                (60,Input::Stmt(Stmt::Let{name,expr,..}))=>{
                    pairs.extend([store.name(name),NONE]);Some(expr)
                }
                (61,Input::Node(Node::Each{var,index,list,..}))=>{
                    pairs.extend([store.name(var),NONE]);
                    if let Some(i)=index{pairs.extend([store.name(i),NONE]);}
                    Some(list)
                }
                (62,Input::Node(Node::Match{subject,some,..}))=>{
                    pairs.extend([store.name(&some.0),NONE]);Some(subject)
                }
                (63,Input::Expr(Expr::Match{subject,var,..}))=>{
                    pairs.extend([store.name(var),NONE]);Some(subject)
                }
                (63,Input::Stmt(Stmt::Match{subject,some,..}))=>{
                    pairs.extend([store.name(&some.0),NONE]);Some(subject)
                }
                (65,Input::Expr(Expr::Arrow{params,..}))=>{
                    for n in params{pairs.extend([store.name(n),NONE]);}None
                }
                (66,Input::Index(j))=>{
                    let f=&c.file.fns[j];
                    store.params(&mut pairs,&f.params,shapes.fns.get(&f.name).map(|a|a.0.as_slice()).unwrap_or_default());
                    None
                }
                (67,Input::Index(j))=>{
                    store.params(&mut pairs,&root.actions[j].params,c.types.components[0].actions.get(j).map(Vec::as_slice).unwrap_or_default());
                    None
                }
                _=>panic!("invalid K type request {cmd:?}")
            };
            let name=if let Some(Expr::Ident(n,_))=expr{store.name(n)}else{NONE};
            expressions.push(expr);
            events.extend([cmd[0],cmd[1],name,first.try_into().unwrap(),(pairs.len()-first).try_into().unwrap()]);
        }
        let mut scopes=vec![0;11+4*expressions.len()];
        let mut bindings=vec![0;2*pairs.len()];
        let mut entries=vec![0;9*expressions.len()];
        let mut answers=vec![];
        let mut ask=[0;2];
        loop{
            let next=api::cl_warnings_count_walk(&mut tree.data,&events,&store.types,&answers,&mut pairs,
                &mut scopes,&mut bindings,&mut entries,&mut ask).unwrap();
            if next==0{return tree}
            assert!(next as usize<=expressions.len() && answers.len()/3<expressions.len(),"invalid count walk {next}");
            let x=expressions[next as usize-1].unwrap();
            let scope=store.scope(c,ask[0],ask[1]!=0,&scopes,&bindings);
            let ty=infer(x,&scope,shapes).map(|t|store.ty(&t)).unwrap_or(NONE-1);
            answers.extend([next-1,ask[0],ty]);
        }
    }
}
