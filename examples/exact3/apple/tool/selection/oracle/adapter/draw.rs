// Convert only columns, owned return values and the four emitted streams.
type AtDrawReply=std::result::Result<(Vec<u8>,Vec<u32>,Vec<u64>),String>;

fn at_draw_run(plan:&exact_plan::Plan,resident:bool,mut query:impl FnMut()->AtDrawReply,
               mut warning:impl FnMut(usize,String))->crate::Result<CanvasSelection> {
    let mut out=CanvasSelection{drawers:Vec::new(),has_undrawn:false,refusals:Vec::new(),single_refusal:None};
    let v=super::at_views::project(plan);
    let surfaces:Vec<_>=plan.surfaces.iter().flat_map(|s|[s.name.0,s.args.len]).collect();
    let mut ids=vec![0;plan.nodes.len()];
    let mut colour=vec![0;256];
    let mut rows=vec![0;5];
    let mut dst=Vec::new();
    let mut names=Vec::new();
    let mut ends=Vec::new();
    let mut arities=Vec::new();
    let mut complete=0;
    loop {
        let n=crate::at_bridge::at_selection_canvas_selection(&v.nodes,&v.bindings,&v.derives,&surfaces,
            &plan.code,&v.spans,&v.text,resident,complete,&names,&ends,&arities,&mut ids,&mut colour,&mut rows,&mut dst).unwrap();
        match n {
            -3=>{
                assert_eq!(complete,0);
                complete=match query() {
                    Ok((buf,stops,counts))=>{names=buf;ends=stops;arities=counts;1},
                    Err(error)=>{names=error.into_bytes();2}
                };
                continue
            },
            -2=>{colour.resize(super::at_views::larger(colour.len()),0);continue},
            -1=>{rows.resize(super::at_views::larger(rows.len()),0);continue},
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
                4=>warning(key,message),
                _=>unreachable!()
            }
        }
        return Ok(out)
    }
}

fn at_draw_fetch(mut host: impl FnMut(i64,&[u8])->(u32,Vec<u8>))->AtDrawReply {
    let mut state=[0;2];
    let mut event=0;
    let mut reply=Vec::new();
    let mut dst=Vec::new();
    let mut names=Vec::new();
    let mut words=Vec::new();
    loop {
        let op=crate::at_bridge::at_selection_canvas_fetch(event,&reply,&mut state,&mut dst).unwrap();
        if op < -2 {
            dst.resize(usize::try_from(-op-2).unwrap(),0);
            continue
        }
        let value=&dst[..state[1] as usize];
        match op {
            1..=3=>{(event,reply)=host(op,value);}
            4=>{
                names.resize(reply.len(),0);
                words.resize(super::at_views::roster_words(reply.len()),0);
                let n=crate::at_bridge::at_selection_drawer_roster(&reply,&mut names,&mut words).unwrap();
                if n == -2 { event=2; }
                else {
                    words.truncate(3*usize::try_from(n).unwrap());
                    event=1;
                }
            }
            0=>{
                let ends=words.chunks_exact(3).map(|r|r[1] as u32).collect();
                let arity=words.chunks_exact(3).map(|r|r[2]).collect();
                return Ok((names,ends,arity))
            }
            6..=8=>return Err(std::str::from_utf8(value).unwrap().to_owned()),
            9=>{
                let mut diagnostic=vec![0;value.len()+128];
                loop {
                    let n=crate::at_bridge::at_selection_drawer_error(&reply,value,&mut names,&mut diagnostic).unwrap();
                    if n<0 { diagnostic.resize(super::at_views::larger(diagnostic.len()),0);continue }
                    assert!(n>0);
                    diagnostic.truncate(n as usize);
                    return Err(String::from_utf8(diagnostic).unwrap())
                }
            }
            _=>panic!("invalid roster transition {op}"),
        }
    }
}

fn at_draw_publish(selected:CanvasSelection)->crate::Result<Vec<String>> {
    let mut bytes=Vec::new();
    let mut ends=Vec::new();
    for (_,msg) in selected.refusals {
        bytes.extend_from_slice(msg.as_bytes());
        ends.push(bytes.len().try_into().unwrap());
    }
    let single=selected.single_refusal.as_deref();
    let mut dst=Vec::new();
    loop {
        let n=crate::at_bridge::at_selection_canvas(&bytes,&ends,single.unwrap_or_default().as_bytes(),
            single.is_some(),&mut dst).unwrap();
        if n==0 {return Ok(selected.drawers);}
        let len=usize::try_from(n-1).unwrap();
        if len>dst.len() {dst.resize(len,0);continue}
        dst.truncate(len);
        return Err(String::from_utf8(dst).unwrap().into())
    }
}

fn at_draw_entry(plan:&exact_plan::Plan,app:&std::path::Path,resident:bool,compile_only:bool)->i64 {
    let projection=super::at_views::project(plan);
    let mut path=Vec::new();
    let mut completion=0;
    loop {
        let op=crate::at_bridge::at_selection_canvas_entry(&projection.nodes,resident,compile_only,completion,&mut path).unwrap();
        match op {
            0..=2=>return op,
            n if n<0=>path.resize(usize::try_from(-n).unwrap(),0),
            n=>{
                let relative=std::str::from_utf8(&path[..n as usize]).unwrap();
                completion=if app.join(relative).is_file() {1} else {2};
            }
        }
    }
}
