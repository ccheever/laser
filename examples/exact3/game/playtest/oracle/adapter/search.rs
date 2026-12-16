fn pack_frames(frames:&[Frame])->Vec<u8>{
    let mut bytes=Vec::new();
    for frame in frames{
        let tag=match frame{
            Frame::Arguments{..}=>21u32,
            Frame::Messages{..}=>22,
            Frame::Player{player,..}=>256+player.0 as u32
        };
        let mut events=Vec::new();
        for e in frame.events(){crate::clock::field(&mut events,&exact_game_data::encode(e));}
        bytes.extend(frame.ordinal().to_le_bytes());
        bytes.extend(tag.to_le_bytes());
        crate::clock::field(&mut bytes,&events);
    }
    bytes
}

struct Delta{
    tick:Tick,
    difference:Option<Difference>,
    frames:Option<(Vec<Frame>,Vec<Frame>)>
}

fn search<G:Game>(left:&Capsule,right:&Capsule,identity:exact_game_core::Identity)->Result<Option<Delta>,PlaytestError>{
    use exact_game_replay::Probe;
    let refused=|e:exact_game_replay::Error|PlaytestError::InputRefused(diagnostic(13,&[],e.code(),&e.to_string()));
    let mut a=Replay::open::<G>(left,identity).map_err(refused)?;
    let mut b=Replay::open::<G>(right,identity).map_err(refused)?;
    let (start,end)=a.range();
    let (other,until)=b.range();
    let mut q=pt::gr_search(start.0,end.0,a.cadence().0,a.cadence().1,other.0,until.0,b.cadence().0,b.cadence().1).unwrap();
    let mut difference=None;
    loop{
        let tick=Tick(q.tick);
        let (x,y)=match q.request{
            0=>return Ok(None),
            1|6=>{
                let at=Tick(pt::gr_search_at(&q).unwrap());
                difference=first_difference(&a.save(at).map_err(refused)?,&b.save(at).map_err(refused)?)
                    .map_err(|e|PlaytestError::InputRefused(diagnostic(19,&[],&e.to_string(),"")))?;
                (match &difference{None=>0,Some(d) if d.section==Section::Input=>1,_=>2},0)
            }
            2..=4=>(a.chain(tick).map_err(refused)?,b.chain(tick).map_err(refused)?),
            5=>(a.fold(tick,q.left).map_err(refused)?,b.fold(tick,q.right).map_err(refused)?),
            7=>return Ok(Some(Delta{tick,difference,frames:(q.frames!=0).then(||(a.frames(tick),b.frames(tick)))})),
            code=>{
                let mut dst=[0;256];
                let n=pt::gr_refusal(&mut dst,code,0,0,0,&[],&[],&[]).unwrap();
                return Err(PlaytestError::InputRefused(diagnostic(20,&[code.into()],std::str::from_utf8(&dst[..n as usize]).unwrap(),"")));
            }
        };
        q=pt::gr_answer(&q,x,y,a.ticks_stepped()+b.ticks_stepped(),a.ticks_folded()+b.ticks_folded()).unwrap();
    }
}

fn input_difference(a:&[Frame],b:&[Frame])->Option<String>{
    let mut hit=[0;4];
    if !pt::pt_frames(&pack_frames(a),&pack_frames(b),&mut hit).unwrap(){return None;}
    let [ordinal,index,slot,op]=hit;
    let index=index as usize;
    let a=if op&4!=0{a[slot as usize].events()}else{&[]};
    let b=if op&8!=0{b[slot as usize].events()}else{&[]};

    let describe = |events: &[InputEvent]| match events.get(index) {
        Some(e) => diagnostic(1,&[e.player.0.into(),e.at.0],&format!("{:?}",e.kind),""),
        None => diagnostic(2,&[],"",""),
    };
    let values = Difference::at(Section::Input, describe(a), describe(b));
    Some(diagnostic(3,&[ordinal,index as u64],&values.a,&values.b))
}
