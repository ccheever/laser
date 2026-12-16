// The checked producer lends its types. K owns occurrence identity,
// scoped child links and the distinct failed / missing / typed replies.
#[derive(Copy,Clone)]
struct Visit<'a> {
    table:&'a [u64],
    types:&'a [Ty],
    at:usize,
    scope:u32,
}
impl<'a> Visit<'a> {
    fn child(self,side:usize)->Option<Self>{
        let link=self.table[self.at+1+side];
        let id=link as u32;
        (id!=u32::MAX).then(||Self{at:5*id as usize,scope:(link>>32) as u32,..self})
    }
    fn answer(self)->Option<Option<Ty>>{
        let word=self.table[self.at];
        match word>>32 {
            0=>None,
            1=>Some(None),
            2=>Some(Some(self.types[word as u32 as usize].clone())),
            _=>panic!("invalid occurrence state")
        }
    }
}

struct CheckedVisits {
    types:Vec<Ty>,
    table:Vec<u64>,
}
impl CheckedVisits {
    fn new(e:&Expr,scope:&Scope,shapes:&contract_types::Shapes)->Self {
        let mut trace=Vec::new();
        let inferred=contract_types::lowering_trace(e,scope,shapes,&mut trace,u32::MAX,0).ok();
        trace[0].2=Some(inferred);
        let mut events=Vec::with_capacity(3*trace.len());
        let mut loan=Loan::default();
        for (parent,edge,value) in &trace {
            let handle=match value {
                None=>u32::MAX,
                Some(None)=>u32::MAX-1,
                Some(Some(t))=>loan.lend(t)
            };
            events.extend([*parent,*edge,handle]);
        }
        if loan.types.is_empty(){loan.types.extend([1,0,0]);}
        let mut table=vec![0;5*(events.len()/3)];
        assert!(cl_ffi::cl_expr_occurrences(1,&events,&loan.types,&mut vec![0;3+4*trace.len()],&mut table).unwrap());
        Self{types:loan.values.into_iter().cloned().collect(),table}
    }
    fn root(&self)->Visit<'_>{Visit{table:&self.table,types:&self.types,at:0,scope:0}}
    fn clear(&mut self){
        assert!(cl_ffi::cl_expr_clear_visits(1,&mut self.table).unwrap());
        assert!(self.table.iter().all(|&v|v==u64::from(u32::MAX)));
    }
}

fn reference(asm:&mut Asm,kind:u32,target:u32,ty:&Ty,locals:u16,visit:Option<Visit<'_>>)->Ty{
    // Each fragment borrows one checked type and one lexical scope.
    let mut loan=Loan::default();
    let id=loan.lend(ty);
    let rows=[7,0,0,target,kind];
    let mut bytes=[0;16];
    let result=cl_ffi::cl_expr_typed(1,visit.map_or(0,|v|v.scope),0,id,locals.into(),kind,target,u32::MAX,true,
                                   &loan.types,&rows,&[],&mut bytes,&[],&[]).unwrap();
    let size=result as u32 as usize;
    assert!(size>0);
    asm.expressions_append(&bytes[..size]);
    loan.values[(result>>32) as usize].clone()
}

pub(crate) fn finish(builder: &mut exact_plan::builder::PlanBuilder, asm: Asm) -> exact_plan::Code {
    let (bytes, labels, patches) = asm.expressions_parts();
    builder.expressions_admit(bytes, |scratch, pool, spans| {
        cl_ffi::cl_expr_finish(scratch, &labels, &patches, pool, spans).unwrap()
    })
}
