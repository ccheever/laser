        match lo_pending(&mut pending_rows,2,0) {
            1 => (),
            2 => {
                record_pass(verdict,unit,&receipt_path,key,true);
                continue;
            }
            3 => {
                let first=&verdict.failures[pending_rows[5] as usize-1];
                verdict.failures.push(Finding {
                    command:first.command.clone(), ..finding(unit,first.reason.clone())
                });
                continue;
            }
            4 => continue,
            _ => unreachable!(),
        }
