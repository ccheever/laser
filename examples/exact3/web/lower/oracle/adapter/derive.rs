impl DeriveFacts {
    pub(crate) fn compute(plan: &Plan) -> Self {
        let bodies:Vec<_>=plan.derives.iter().flat_map(|d|[d.body.offset,d.body.len]).collect();
        let flags:Vec<_>=plan.derives.iter().enumerate().map(|(i,d)|
            u8::from(d.owner.is_some()) | (u8::from(crate::derive::read_may_refuse(plan,i as u32))<<1)
            | (u8::from(capture_thunk(plan,&d))<<2) | (u8::from(crate::resource::guarded(plan,None))<<3)
            | (u8::from(crate::active::numeric(plan,d.ty))<<4)).collect();
        let rows=plan_facts(&plan.code,&bodies,&flags);
        Self { const_derives:rows.iter().map(|v|v&1!=0).collect(),
               derive_traps:rows.iter().map(|v|v&2!=0).collect() }
    }
}

