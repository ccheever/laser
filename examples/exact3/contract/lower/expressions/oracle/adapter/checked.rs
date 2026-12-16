// One synchronous type loan. Keep Rust values only to convert the dense
// type ID returned by K back to the checker's borrowed representation.
#[derive(Default)]
pub(crate) struct Loan<'a> {
    words:std::collections::BTreeMap<String,u32>,
    values:Vec<&'a Ty>,
    pub(crate) types:Vec<u32>,
    edges:Vec<u32>,
}
impl<'a> Loan<'a> {
    fn word(&mut self,word:&str)->u32 {
        let next=u32::try_from(self.words.len()).unwrap();
        *self.words.entry(word.to_owned()).or_insert(next)
    }
    pub(crate) fn lend(&mut self,t:&'a Ty)->u32 {
        let mut items=Vec::new();
        let (tag,first,aux)=match t {
            Ty::Enum(names)=>{items.extend(names.iter().map(|n|self.word(n))); (0,0,0)}
            Ty::Id(entity,carrier)=>(1,self.word(entity),u32::from(*carrier==contract_syntax::IdCarrier::Number)),
            Ty::TaggedEnum(name)=>(2,self.word(name),0),
            Ty::Number=>(3,0,0), Ty::String=>(4,0,0), Ty::Bool=>(5,0,0), Ty::Unit=>(6,0,0),
            Ty::Option(t)=>(7,self.lend(t),0), Ty::List(t)=>(8,self.lend(t),0),
            Ty::BoundedList(t,n)=>(9,self.lend(t),*n),
            Ty::Record(name)=>(10,self.word(name),0),
            Ty::Action(None)=>(11,u32::MAX,0),
            Ty::Action(Some(args))=>{items.extend(args.iter().map(|t|self.lend(t)));(11,0,0)}
            Ty::Unknown=>(12,0,0)
        };
        self.types.resize(7+4*self.values.len(),0);
        self.edges.resize(self.edges.len()+items.len(),0);
        let id=cl_ffi::cl_expr_intern(1,tag,first,aux,&items,&mut self.types,&mut self.edges)
            .unwrap().checked_sub(1).expect("rejected type loan");
        if id as usize==self.values.len(){self.values.push(t)}
        id
    }
}

fn bind(scope:&Scope,base:u32,mode:u32,motion:bool,params:Vec<(String,Ty)>)->(Scope,u16) {
    let mut loan=Loan::default();
    let mut pairs=Vec::new();
    for (name,t) in &params {pairs.extend([loan.word(name),loan.lend(t)]);}
    let mut slots=vec![0;params.len()];
    let count=cl_ffi::cl_expr_bind(base,mode,motion,&pairs,&mut slots).unwrap()
        .checked_sub(1).expect("refused checked frame");
    let mut inner=if mode==1 {Scope::default()} else {scope.clone()};
    inner.push(params.into_iter().zip(slots).map(|((n,t),i)|(n,Ref::Local(i),t)).collect());
    (inner,u16::try_from(count).unwrap())
}

fn lookup<'a>(scope:&'a Scope,name:&str)->Option<(Ref,&'a Ty)> {
    let mut loan=Loan::default();
    let mut frames=Vec::new();
    let mut rows=Vec::new();
    let query=loan.word(name);
    for (region,bindings) in scope.lowering_frames(){
        for (n,r,t) in bindings {
            let (kind,index)=match *r {
                Ref::Slot(i)=>(0,i), Ref::Derive(i)=>(1,i), Ref::Resource(i)=>(2,i),
                Ref::Mutation(i)=>(3,i), Ref::Action(i)=>(4,i), Ref::Prop(i)=>(5,i),
                Ref::Param(i)=>(6,i), Ref::Item(i)=>(7,i), Ref::Index(i)=>(8,i),
                Ref::Bound(i)=>(9,i), Ref::Local(i)=>(10,i)
            };
            rows.extend([loan.word(n),kind,index,loan.lend(t)]);
        }
        frames.extend([u32::try_from(rows.len()/4).unwrap(),region.into()]);
    }
    let mut reply=[0;3];
    if loan.types.is_empty(){loan.types.resize(3,0)}
    match cl_ffi::cl_expr_lookup(1,query,&frames,&rows,&loan.types,&mut vec![0;7+2*frames.len()],
                                 &mut vec![0;rows.len()],&mut reply).unwrap(){
        1=>None,
        2=>{
            let [kind,i,ty]=reply;
            let constructors:[fn(u32)->Ref;11]=[Ref::Slot,Ref::Derive,Ref::Resource,Ref::Mutation,
                Ref::Action,Ref::Prop,Ref::Param,Ref::Item,Ref::Index,Ref::Bound,Ref::Local];
            Some((constructors[kind as usize](i),loan.values[ty as usize]))
        }
        _=>panic!("invalid checked scope")
    }
}

fn member<'a>(shapes:&'a contract_types::Shapes,t:&Ty,name:&str,span:Span)->Result<Option<(usize,&'a Ty)>,LowerError>{
    let Ty::Record(entity)=t else {return Ok(None)};
    let Some(fields)=shapes.map.get(entity) else {return Ok(None)};
    let mut loan=Loan::default();
    let mut pairs=Vec::with_capacity(2*fields.len());
    for (n,t) in fields {pairs.extend([loan.word(n),loan.lend(t)]);}
    if loan.types.is_empty(){loan.types.resize(3,0)}
    let result=cl_ffi::cl_expr_field(1,loan.word(entity),loan.word(name),&pairs,&loan.types,
                                    &mut vec![0;pairs.len()]).unwrap();
    if result==u64::MAX {return Ok(None)}
    if result>>63!=0 {
        return Err(LowerError{id:crate::OPERAND_LIMIT,message:limit_message(0,result as u32 as usize,name),span})
    }
    let packed=result.checked_sub(1).expect("invalid shape loan");
    Ok(Some(((packed>>32) as usize,loan.values[packed as u32 as usize])))
}
