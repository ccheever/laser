        let mut bounds=[0;5];
        match view.segment(0,selection_index(start),selection_index(end),selection_index(self.trim_start_at(start)),
                           selection_index(self.trim_end_at(end)),&mut bounds).unwrap() {
            0 => return None,
            1 => return Some(0.),
            2 => (),
            _ => unreachable!(),
        }
        let [mut at,first,last,fit,fit_byte]=bounds;
        let fit_end_byte=fit_byte as usize;
        let mut x=indent;
        loop {
            let mut row=[0;5];
            let action=view.clip(0,at,first,last,fit,&mut row).unwrap();
            let [run,begin,end,run_start,seg_end]=row.map(|v|v as usize);
            if action==0 { break; }
            at+=1;
            match action {
                1 => (),
                2 => {
                    x+=self.flow.atomic(run_start).unwrap().width.to_f64();
                    continue;
                }
                3 => continue,
                4 => return None,
                _ => unreachable!(),
            }
            let cache=&self.runs[run];
            let range=begin..end;
