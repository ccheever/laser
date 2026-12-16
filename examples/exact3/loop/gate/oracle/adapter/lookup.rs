        match lo_pending(&mut pending_rows,2,0) {
            1 => (),
            2 => {
                record_pass(verdict,unit,&receipt_path,key,true);
                continue;
            }
            3 => {
                let (step,reason)=failure_rows[pending_rows[4] as usize-1].as_ref().unwrap();
                verdict.failures.push(Finding {
                    command:step.clone(), ..finding(unit,reason.clone())
                });
                continue;
            }
            4 => continue,
            _ => unreachable!(),
        }
