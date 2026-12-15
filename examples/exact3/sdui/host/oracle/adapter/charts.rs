    let mut tape=Vec::new();
    for n in &self.nodes {
        tape.extend([n.parent as u32,crate::bridge::count(n.attrs.len())?]);
        for attr in &n.attrs {
            tape.extend(match attr {
                NodeAttr::Visibility(_)=>[1,0,0],
                NodeAttr::ChartSpec{mark,series_idx}=>[2,*mark as _,*series_idx as _],
                NodeAttr::FormatHint(f)=>[3,*f as _,0],
                _=>[0;3]
            });
        }
    }
    crate::bridge::count(tape.len())?;
    let mut flags=vec![0;self.nodes.len()];
    let graph=self.graph.as_ref();
    let mut charts=vec![];
    let mut job=[0;9];
    let (mut done,mut rc,mut visible)=(0,0,false);
    loop {
        done=crate::k::sh_walk(done,rc,graph.is_some(),visible,&tape,&mut flags,&mut job).unwrap();
        match done {
            0=>return Ok(charts),
            1=>{
                let attr=&self.nodes[job[8] as usize].attrs[job[7] as usize-1];
                let NodeAttr::Visibility(expr)=attr else{unreachable!()};
                match graph.unwrap().eval(expr){
                    Ok(v)=>visible=v.as_bool(),
                    Err(e)=>rc=e as u32+1
                }
            }
            2=>{
                let g=graph.unwrap();
                let series=u16::try_from(job[5]).map_err(|_|WireError::BudgetExceeded)?;
                let mark=ChartMark::from_u8(job[4] as _).unwrap();
                let fmt=NumFmt::from_tag(job[6] as _).unwrap();
                let result=g.series_points(series).ok_or(WireError::InvalidTag).and_then(|pts|
                    lower_chart(mark,series,g.series_name(series).unwrap_or("series"),pts,fmt,viewport_w,viewport_h)
                    .map_err(|_|WireError::BudgetExceeded));
                match result {
                    Ok(chart)=>charts.push(chart),
                    Err(e)=>rc=e as u32+1
                }
            }
            4=>return Err(WireError::InvalidTag),
            x=>return Err(crate::bridge::error(x-16).unwrap_err())
        }
    }
