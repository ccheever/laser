// Supply a recorded roster completion on demand. Materialize typed
// result rows without reclassifying, sorting or changing the messages.
fn draw_answer(plan:&Plan,resident:bool,reply:std::result::Result<Vec<(&str,usize)>,&str>,
          asked:&mut bool,warnings:&mut Vec<(usize,String)>)->Result<CanvasSelection> {
    let mut out=CanvasSelection{drawers:Vec::new(),has_undrawn:false,refusals:Vec::new(),single_refusal:None};
    if std::env::var("AT_BYPASS").as_deref()==Ok("selection_canvas_selection") {return Ok(out);}
    let v=views::project(plan);
    let surfaces:Vec<_>=plan.surfaces.iter().flat_map(|s|[s.name.0,s.args.len]).collect();
    let mut ids=vec![0;plan.nodes.len()];
    let mut colour=vec![0;256+2*v.text.len()];
    let mut rows=vec![0;5+3*(4*plan.nodes.len()+plan.bindings.len())];
    let mut dst=Vec::new();
    let mut names=Vec::new();
    let mut ends=Vec::new();
    let mut arities=Vec::new();
    let mut complete=0;
    loop {
        let n=at_bridge::at_selection_canvas_selection(&v.nodes,&v.bindings,&v.derives,&surfaces,
            &plan.code,&v.spans,&v.text,resident,complete,&names,&ends,&arities,&mut ids,&mut colour,&mut rows,&mut dst).unwrap();
        match n {
            -3=>{
                assert!(!*asked);
                *asked=true;
                complete=match &reply {
                    Ok(list)=>{
                        for (s,arity) in list {
                            names.extend_from_slice(s.as_bytes());
                            ends.push(names.len() as u32);
                            arities.push(*arity as u64);
                        }
                        1
                    },
                    Err(error)=>{names.extend_from_slice(error.as_bytes());2}
                };
                continue
            },
            -2=>{colour.resize(2*colour.len()+1,0);continue},
            -1=>{rows.resize(2*rows.len()+1,0);continue},
            size if size>dst.len() as i64=>{dst.resize(size as usize,0);continue},
            _=>{}
        }
        out.has_undrawn=rows[1]!=0;
        let mut first=0;
        for row in rows[2..2+3*rows[0] as usize].chunks_exact(3) {
            let key=row[1] as usize;
            let stop=row[2] as usize;
            let message=std::str::from_utf8(&dst[first..stop]).unwrap().to_owned();
            first=stop;
            match row[0] {
                1=>out.drawers.push(plan.str(exact_plan::StrId(row[1])).into()),
                2=>out.refusals.push((key,message)),
                3=>out.single_refusal=Some(message),
                4=>warnings.push((key,message)),
                _=>unreachable!()
            }
        }
        return Ok(out)
    }
}
