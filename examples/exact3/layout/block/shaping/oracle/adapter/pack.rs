fn pair(h:u64)->[u32;2]{[h as u32,(h>>32) as u32]}
fn config(styles:&[TextStyle],at:usize,env:EnvRevision,epoch:Epoch,rev:u64)->Vec<u32>{
    let mut r=vec![2,at as u32,styles.len() as u32];
    for v in [env.0,epoch.0,rev]{r.extend(pair(v));}
    for s in styles.iter().skip(at).take(32){r.extend([s.font.size.to_bits(),u32::from(s.font.weight)]);}
    r
}
fn recipe(phase:u32,input:&ShapeInput,at:usize,count:usize,done:usize,em:f32)->Vec<u32>{
    vec![8,phase,input.level.0 as u32,input.target.start as u32,input.target.end as u32,
        at as u32,count as u32,done as u32,em.to_bits(),input.font.0,input.font.size().to_bits()]
}
fn copies(run:&ShapedRun,done:[usize;3])->[u32;7]{
    [9,run.glyphs.len() as u32,run.unsafe_to_break.as_ref().map_or(0,Vec::len) as u32,
        run.unsafe_to_concat.as_ref().map_or(0,Vec::len) as u32,done[0] as u32,done[1] as u32,done[2] as u32]
}
fn text_header(shown:&ShapeParagraph,old:&ShapeParagraph,at:usize)->Vec<u32>{
    let mut r=vec![6,old.ptr_eq(shown) as u32,shown.len() as u32,old.len() as u32,at as u32];
    r.extend(pair(shown.hash()));r.extend(pair(old.hash()));r
}
fn decision(len:usize,result:Option<&Option<ShapeResult>>,failed:bool,copy:bool,poll:bool)->[u32;7]{
    let (kind,n)=match result{None=>(0,0),Some(None)=>(1,0),Some(Some(Ok(run)))=>(2,run.glyphs.len()),Some(Some(Err(_)))=>(3,0)};
    [7,len as u32,kind,n as u32,failed as u32,copy as u32,poll as u32]
}
