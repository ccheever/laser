            let found=named(&rd).or_else(||{
                let slots:Vec<_>=rd.slots.iter().map(|&i|u32::try_from(i).unwrap()).collect();
                let derives:Vec<_>=rd.derives.iter().map(|&i|u32::try_from(i).unwrap()).collect();
                let id=cli_k::cli_fp_origin(&slots,&derives,split,&holds).unwrap();
                match id {
                    0=>None,
                    n if n<=split=>Some(json!({"slot":plan.str(plan.slots[(n-1) as usize].name)})),
                    n=>Some(json!({"derive":plan.str(plan.derives[(n-split-1) as usize].name)}))
                }
            });
