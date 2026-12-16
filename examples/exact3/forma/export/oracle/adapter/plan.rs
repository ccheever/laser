        let cells=contexts.iter().map(|(c,..)|{
            let from=value(&theirs,c,name);
            let old=value(&ours,c,name);
            laser_forma::forma_export_cell(from.is_some(),old.is_some(),from.zip(old).is_some_and(|(a,b)|same(&a,&b))).unwrap()
        }).collect::<Vec<u8>>();
        let result=refs::receive(|dst|laser_forma::forma_export_plan(in_base(name),declared.is_some(),&cells,dst).unwrap());
        let mut response=crate::View(&result);
        match response.word(){
            1=>return Planned::Unchanged,
            2=>{
                let i=response.word() as usize;
                let context=if i==0{""}else{&contexts[i-1].0};
                return refuse(context,std::str::from_utf8(response.0).unwrap())
            }
            _=>{}
        }
        let index=declared.unwrap();
        let changed=|context:&str|context_id(context).is_some_and(|i|cells[i]==2);
