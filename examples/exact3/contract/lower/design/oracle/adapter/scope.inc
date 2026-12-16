
// Keep the original type objects alive. Only the type directory crosses
// the ABI. Leaf name and edge offsets refer to the same private loan.
pub(super) fn design_typed(expr:&Expr, typing:&Typing)->Option<contract_types::Ty> {
    use contract_types::{Ref,Ty};
    let Expr::Ident(name,_) = expr else {return typed(expr,typing)};
    let mut frames=Vec::new();
    let mut rows=Vec::new();
    let mut types=vec![1,0,0];
    let mut objects=Vec::new();
    let mut edges=Vec::new();
    let mut names=vec![name.as_str(),typing.scope.component()];
    fn add<'a>(t:&'a Ty, types:&mut Vec<u32>, objects:&mut Vec<&'a Ty>,
               edges:&mut Vec<u32>, names:&mut Vec<&'a str>)->u32 {
        let mut spelling=|text:&'a str|{names.push(text);u32::try_from(names.len()-1).unwrap()};
        let shape=match t {
            Ty::Enum(values)=>{
                let at=edges.len();
                edges.extend(values.iter().map(|s|spelling(s)));
                [0,at.try_into().unwrap(),values.len().try_into().unwrap(),0]
            }
            Ty::Id(n,carrier)=>[1,spelling(n),0,u32::from(matches!(carrier,contract_syntax::IdCarrier::Number))],
            Ty::TaggedEnum(n)=>[2,spelling(n),0,0],
            Ty::Number=>[3,0,0,0],Ty::String=>[4,0,0,0],Ty::Bool=>[5,0,0,0],Ty::Unit=>[6,0,0,0],
            Ty::Option(child)=>[7,add(child,types,objects,edges,names),0,0],
            Ty::List(child)=>[8,add(child,types,objects,edges,names),0,0],
            Ty::BoundedList(child,n)=>[9,add(child,types,objects,edges,names),0,*n],
            Ty::Record(n)=>[10,spelling(n),0,0],
            Ty::Action(None)=>[11,u32::MAX,0,0],
            Ty::Action(Some(args))=>{
                let items:Vec<_>=args.iter().map(|t|add(t,types,objects,edges,names)).collect();
                let at=edges.len();
                edges.extend(items);
                [11,at.try_into().unwrap(),args.len().try_into().unwrap(),0]
            }
            Ty::Unknown=>[12,0,0,0]
        };
        let id=types[1];
        types[1]+=1;
        types.extend(shape);
        objects.push(t);
        id
    }
    for (region,frame) in typing.scope.design_frames() {
        for (key,r,t) in frame {
            let (kind,index)=match *r {
                Ref::Slot(i)=>(0,i),Ref::Derive(i)=>(1,i),Ref::Resource(i)=>(2,i),
                Ref::Mutation(i)=>(3,i),Ref::Action(i)=>(4,i),Ref::Prop(i)=>(5,i),
                Ref::Param(i)=>(6,i),Ref::Item(i)=>(7,i),Ref::Index(i)=>(8,i),
                Ref::Bound(i)=>(9,i),Ref::Local(i)=>(10,i)
            };
            let ty=add(t,&mut types,&mut objects,&mut edges,&mut names);
            rows.extend([u32::try_from(names.len()).unwrap(),kind,index,ty]);
            names.push(key);
        }
        frames.extend([u32::from(region),u32::try_from(rows.len()).unwrap()]);
    }
    types[2]=edges.len().try_into().unwrap();
    let (ids,_)=super::design_packet::keys(names.iter().map(|s|(*s,0)));
    for row in rows.chunks_exact_mut(4) {row[0]=ids[row[0] as usize];}
    let id=crate::ffi::cl_theme_scan_ident(ids[1],ids[0],&[],&frames,&rows,&types,
        &mut vec![0;7+2*frames.len()],&mut vec![0;rows.len()]).unwrap();
    assert_ne!(id,u32::MAX);
    id.checked_sub(1).map(|i|objects[i as usize].clone())
}
