// Only the contract-types dependency needs a native Scope argument.
// Frame lifetimes and the identity of each query come from K.
use contract_types::{Ref,Scope,Ty,infer};
fn params(names:&[contract_syntax::Param],types:&[Ty])->Vec<(String,Ref,Ty)>{
    names.iter().enumerate().map(|(i,a)|(a.name.clone(),Ref::Param(u32::try_from(i).unwrap()),
        types.get(i).cloned().unwrap_or(Ty::Unknown))).collect()
}
impl Tree{
    pub fn counts(c:&Checked<'_>)->Tree{
        let Projection{mut tree,loans,ordinal}=Projection::<false>::new(c);
        let mut commands=vec![0;(ordinal as usize).checked_mul(6).unwrap()+2];
        let size=super::api::cl_warnings_count_plan(&tree.data,&mut commands).unwrap() as usize;
        assert!(size>=2 && size<=commands.len() && size%2==0);
        assert_eq!(&commands[size-2..size],&[0,0]);
        let root=&c.expanded.root;
        let shapes=&c.types.shapes;
        let mut scope=Scope::default();
        for cmd in commands[..size-2].chunks_exact(2){
            let p=cmd[1] as usize;
            let i=u32::from_le_bytes(tree.data[p+8..p+12].try_into().unwrap()) as usize;
            let ty=|x:&Expr|infer(x,&scope,shapes).unwrap_or(Ty::Unknown);
            let bound=|x:&Expr|match ty(x){Ty::Option(t)=>*t,_=>Ty::Unknown};
            match (cmd[0],loans[i]){
                (1,_)=>scope=c.types.component_scope(root,&c.types.components[0]),
                (2,_)=>scope.pop(),
                (3,_)=>scope.leave_action(),
                (4,_)=>scope.push_region(None),
                (54,Input::Expr(x))=>tree.data[p+37]=if ty(x)==Ty::Number{1}else{2},
                (58,Input::Node(Node::Let{name,value,..}))=>scope.push(vec![(name.clone(),Ref::Local(0),ty(value))]),
                (59,Input::Expr(Expr::Let{name,value,..}))=>scope.push(vec![(name.clone(),Ref::Bound(0),ty(value))]),
                (60,Input::Stmt(Stmt::Let{name,expr,..}))=>scope.push(vec![(name.clone(),Ref::Bound(0),ty(expr))]),
                (61,Input::Node(Node::Each{var,index,list,..}))=>{
                    let item=match ty(list){Ty::List(t)|Ty::BoundedList(t,_)=>*t,_=>Ty::Unknown};
                    scope.push_each(var,index.as_deref(),item);
                }
                (62,Input::Node(Node::Match{subject,some,..}))=>
                    scope.push_region(Some((some.0.clone(),Ref::Bound(0),bound(subject)))),
                (63,Input::Expr(Expr::Match{subject,var,..}))=>
                    scope.push_region(Some((var.clone(),Ref::Bound(0),bound(subject)))),
                (63,Input::Stmt(Stmt::Match{subject,some,..}))=>
                    scope.push_region(Some((some.0.clone(),Ref::Bound(0),bound(subject)))),
                (65,Input::Expr(Expr::Arrow{params,..}))=>
                    scope.push(params.iter().map(|n|(n.clone(),Ref::Bound(0),Ty::Unknown)).collect()),
                (66,Input::Index(j))=>{
                    let f=&c.file.fns[j];
                    scope=Scope::default();
                    scope.push(params(&f.params,shapes.fns.get(&f.name).map(|a|a.0.as_slice()).unwrap_or_default()));
                }
                (67,Input::Index(j))=>{
                    scope.enter_action();
                    scope.push(params(&root.actions[j].params,c.types.components[0].actions.get(j).map(Vec::as_slice).unwrap_or_default()));
                }
                _=>panic!("invalid K type request {cmd:?}")
            }
        }
        tree
    }
}
