pub(crate) fn clip_loan(clips:&[exact_game_clips::Clip])->(Vec<u8>,Vec<u32>){
    use exact_game_clips::Interp;
    let mut names=vec![];
    let mut words=vec![];
    for clip in clips{
        let root=clip.root().map(|c|clip.channels().iter().position(|other|std::ptr::eq(other,c)).unwrap()as u32);
        words.extend([clip.name().len()as u32,clip.length(),clip.channels().len()as u32,
            clip.markers().len()as u32,root.unwrap_or(u32::MAX)]);
        names.extend(clip.name().as_bytes());
        for channel in clip.channels(){
            names.extend(channel.name.as_bytes());
            words.extend([channel.name.len()as u32,channel.kind as u32,channel.keys.len()as u32]);
            for k in &channel.keys{
                let (tag,a,b)=match k.interp{
                    Interp::Step=>(0,[0.;4],[0.;4]),
                    Interp::Linear=>(1,[0.;4],[0.;4]),
                    Interp::Cubic{out,into}=>(2,out,into),
                };
                words.extend([k.tick,tag]);
                for v in [k.value,a,b]{words.extend(v.map(f32::to_bits));}
            }
        }
        for m in clip.markers(){
            names.extend(m.name.as_bytes());
            words.extend([m.tick,m.name.len()as u32]);
        }
    }
    (names,words)
}
pub(crate) fn simulation(clips:&[exact_game_clips::Clip],vector:bool)->Vec<u8>{
    let (names,words)=clip_loan(clips);
    let write=|dst:&mut[u8]|ab_bridge::ab_simulation(&names,&words,clips.len()as u32,vector,dst).unwrap()as usize;
    let mut dst=vec![0;write(&mut [])];
    let n=write(&mut dst);
    assert!(n<=dst.len());
    dst.truncate(n);
    dst
}
