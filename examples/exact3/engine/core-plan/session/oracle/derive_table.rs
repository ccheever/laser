mod derive_table {
    use exact_core::demand::CellId;
    use exact_plan::SlotsId;
    include!("derived_records.rs");

    struct State { derives: Vec<Option<Derived>> }
    struct Plan { slots: Vec<()> }

    fn emit(trace:&str, op:u32, input:&[u64], result:&[u64]) {
        super::record(trace,op,"",&[],input,0,result);
    }
    fn lookup(trace:&str, state:&State, index:usize) {
        let row=state.derives.get(index).copied().flatten();
        let reply=match row {
            None=>[3,0,0],
            Some(d)=>[match d.alias { None=>0, Some(Alias::Slot(_))=>1,Some(Alias::Projection(_))=>2 },
                      d.slot.0.into(),d.alias_cell().map_or(0,|cell|cell.0 as u64)],
        };
        emit(trace,168,&[index as u64],&reply);
    }
    fn cases_for<const SELECT:u32>(plan:&exact_plan::Plan, authored:usize) {
        let trace=&format!("derive_bank_{SELECT}_{authored}");
        let session=super::launch(trace,plan,0.,true).unwrap();
        assert!(session.open_modals().is_some());
        let p=Plan{slots:vec![();authored]};
        let mut state=State { derives:vec![None;9] };
        emit(trace,166,&[9],&[]);
        for i in [0,5,8,9,u32::MAX as usize] { lookup(trace,&state,i); }
        for (index,id,payload) in [(7,u32::MAX,Some(usize::MAX)),(1,1,Some(0)),(6,0,None),
                                   (0,0,Some(22)),(5,2,Some(22)),(4,4,None)] {
            let slot=SlotsId(id);
            let derived=if let Some(raw)=payload {
                let cell=CellId(raw);
                include!("derived_alias.rs")
            } else {
                Derived {slot,alias:None}
            };
            state.derives[index]=Some(derived);
            emit(trace,167,&[index as u64,id.into(),authored as u64,u64::from(SELECT!=0),
                             payload.is_some() as u64,payload.unwrap_or(0) as u64],&[]);
            lookup(trace,&state,index);
        }
        let mut cursor=0;
        for (index,d) in state.derives.iter().enumerate() {
            if let Some(cell)=d.as_ref().and_then(Derived::alias_cell) {
                emit(trace,169,&[cursor],&[index as u64+1,1,cell.0 as u64]);
                cursor=index as u64+1;
            }
        }
        emit(trace,169,&[cursor],&[9,0,0]);
        for i in 0..=9 {lookup(trace,&state,i);}
    }
    pub fn cases(plan:&exact_plan::Plan) {
        for authored in [0,1,2,3] {
            cases_for::<0>(plan,authored);
            cases_for::<{exact_core_plan::PAGINATED}>(plan,authored);
        }
    }
}
