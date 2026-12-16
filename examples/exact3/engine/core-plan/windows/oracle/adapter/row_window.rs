        let mut leads=[0;4];
        let jump=match self.jump_buffer {
            None=>0,Some(JumpBuffer::Fixed)=>1,Some(JumpBuffer::ShiftAtEdges)=>2,
        };
        let total=if jump==2 {index.total_height()} else {0.};
        let trial=abi::cp_windows_lead(jump,self.offset,height,self.options.estimate,total,self.lead_mult[0],self.lead_mult[1],&mut leads).unwrap();
        let window=|i:usize|index.window_led(self.offset,height,[f64::from_bits(leads[i]),f64::from_bits(leads[i+1])],[None,None]);
        let mut wider=window(0)?;
        if trial==0{return Ok(wider)}
        let slots=self.mounted.iter().filter(|m|matches!(m.child,Child::Row(_))).count() as u32;
        let needed=wider.segments.iter().map(|r|r.len() as u32).sum();
        if abi::cp_windows_trim(needed,slots,0,0,0,0).unwrap()==0{return Ok(wider)}
        let base=window(2)?;
        let required=base.segments.iter().map(|r|r.len() as u32).sum();
        let above=wider.segments.iter().map(|r|r.end.min(base.overscan.start).saturating_sub(r.start) as u32).sum();
        let pair=|r:&Range<usize>|(r.start as u64)<<32|r.end as u64;
        let choice=abi::cp_windows_trim(needed,slots,required,above,pair(&wider.overscan),pair(&base.overscan)).unwrap();
        if choice==1{return Ok(base)}
        let mut cursor=[choice as u32,slots];
        wider.segments.retain_mut(|r|{
            let result=abi::cp_windows_cut(&mut cursor,r.start as u32,r.end as u32).unwrap();
            *r=(result>>32) as usize..result as u32 as usize;
            result!=0
        });
        wider.overscan=wider.segments[0].start..wider.segments.last().unwrap().end;
        Ok(wider)
