        let mut q=[0i64;8];
        q[1]=max_width.raw()as i64;
        q[2]=precision.raw()as i64;
        let mut reply=(0,0);
        loop {
            let code=engine_k::te_tight(&mut q,self.flow.cells.is_empty(),reply.0,reply.1).unwrap();
            let width=LayoutUnit::from_raw(q[7].try_into().unwrap());
            match code {
                0=>reply=match self.probe_exact(width,shaper.as_mut().map(|s|&mut **s)){
                    Ok(m)=>(m.line_count.try_into().unwrap(),m.max_line_width.raw()),
                    Err(_)=>(-1,0),
                },
                1=>return Ok(width),
                2=>return Err(TightWidthNeedsShaper),
                _=>unreachable!()
            }
        }
    }
}
