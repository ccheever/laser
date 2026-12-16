            let mut used=vec![0;values.len()];
            let mut cursor=[0;2];
            let mut reply=0;
            let reordered=loop {
                match cli_k::cli_snapshot_order(reply,&mut used,&mut cursor).unwrap(){
                    1=>break true,
                    2=>break false,
                    3=>{
                        let ty=fields[cursor[0] as usize].ty;
                        reply=1+u32::from(values[cursor[1] as usize].conforms(plan,ty));
                    }
                    _=>unreachable!("invalid record cursor"),
                }
            };
