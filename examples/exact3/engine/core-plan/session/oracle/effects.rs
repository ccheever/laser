mod effect_cases {
    include!("effects_reference.rs");

    pub fn cases() {
        for n in 0..9 {
            for reject in 0..=n {
                for fail in [false, true] {
                    let (calls,checks,result)=before_reference(n,reject,fail);
                    super::record("before_settlement",147,"",&[],&[n as u64,reject as u64,fail.into()],0,&[calls,checks,result]);
                }
            }
        }
        for mask in 0..32 {
            let select=if mask&1!=0 {exact_core_plan::TIMERS} else { !exact_core_plan::TIMERS };
            let data=mask&2!=0;
            let fields=[(mask>>2)&1,(mask>>3)&1,mask>>4];
            let mut args=[0;12];
            args[..3].copy_from_slice(&fields);
            let task=reference(select,data,&args).0;
            super::record("prepare_work",100,"",&[],&[select.into(),data as u64,fields[0],fields[1],fields[2]],0,&[task]);
        }
        for mask in 0..64 {
            let mut args=[0;12];
            for i in 0..6 { args[3+i]=(mask>>i)&1; }
            let (_,calls,apply,_)=reference(0,false,&args);
            super::record("prepare_panes",101,"",&[],&args[3..9],0,&[calls,apply]);
        }
        for mask in 0..8 {
            let mut args=[0;12];
            for i in 0..3 { args[9+i]=(mask>>i)&1; }
            let allocate=reference(0,false,&args).3;
            super::record("prepare_effects",102,"",&[],&args[9..],0,&[allocate]);
        }
    }
}
