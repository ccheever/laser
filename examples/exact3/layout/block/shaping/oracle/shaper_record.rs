fn trace(r:&[u32],v:&[u32]){
    let mut result=[0;16];result[..v.len()].copy_from_slice(v);
    lb_native::record_packet(r,&result);
}
fn append(r:&mut Vec<u32>,s:&[u8]){
    for c in s.chunks(4){
        let mut b=[0;4];b[..c.len()].copy_from_slice(c);r.push(u32::from_le_bytes(b));
    }
}
fn failed_input(f:&FailedRun)->Vec<u32>{
    let done=f.result.as_ref().map_or(0,|g|g.glyphs.len());
    let mut r=recipe(f.result.is_some() as u32,&f.input,f.at,f.count,done,f.shaper.em);
    let (start,end)=if f.result.is_some() && f.input.level.0%2==1{
        (f.at.saturating_sub(4096).max(f.input.target.start),f.at)
    }else{(f.at,(f.at+4097).min(f.input.target.end))};
    r.extend([start as u32,(end-start) as u32]);
    append(&mut r,&f.input.paragraph.as_bytes()[start..end]);
    r
}
fn failed_output(f:&FailedRun,r:&[u32],poll:&Poll<ShapedRun>){
    let mut h=0u64;
    let mut n=0;
    if r[1]!=0{
        let (glyphs,b,c)=match poll{
            Poll::Ready(run)=>(&run.glyphs[..],run.unsafe_to_break.as_ref().unwrap(),run.unsafe_to_concat.as_ref().unwrap()),
            Poll::Pending=>{let g=f.result.as_ref().unwrap();(&g.glyphs[..],&g.flags[0],&g.flags[1])}
        };
        for i in r[7] as usize..glyphs.len(){
            let g=glyphs[i];n+=1;
            for w in [g.id,g.advance.to_bits(),g.x_offset.to_bits(),g.y_offset.to_bits(),g.cluster,b[i] as u32,c[i] as u32]{
                h=h.wrapping_mul(0x100000001b3)^u64::from(w);
            }
        }
    }
    let [lo,hi]=pair(h);
    trace(r,&[f.at as u32,f.count as u32,f.result.is_some() as u32,poll.is_ready() as u32,n,lo,hi]);
}
fn copy_lens(c:&Copying)->[usize;3]{
    [c.glyphs.len(),c.flags[0].as_ref().map_or(0,Vec::len),c.flags[1].as_ref().map_or(0,Vec::len)]
}
fn text_input(s:&BatchShaper,shown:&ShapeParagraph)->Vec<u32>{
    let held=s.text.as_ref().unwrap_or(shown);
    let mut r=text_header(shown,held,s.compared);
    if !held.ptr_eq(shown) && held.hash()==shown.hash() && held.len()==shown.len(){
        let end=(s.compared+65536).min(shown.len());
        for p in [shown,held]{append(&mut r,&p.as_bytes()[s.compared.min(end)..end]);}
    }
    r
}
fn details(m:FontMetrics)->[u32;7]{
    [m.ascent,m.descent,m.line_gap,m.x_height,m.alphabetic_baseline,m.ideographic_baseline,m.hanging_baseline].map(f32::to_bits)
}
