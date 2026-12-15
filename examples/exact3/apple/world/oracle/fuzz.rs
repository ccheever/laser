// Appended in the test-only reference module beside the original game.
#[test]
fn aw_capture_generated() {
    use crate::k::*;
    let mut seed = 0xade1_3051_6162_7173u64;
    let mut seen = 0;
    let mut counts = [0u32; 4];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let raw = seed.to_le_bytes();
        let a = &raw[..(seed%9) as usize];
        let b = &raw[..((seed>>8)%9) as usize];
        let mark = seed >> 32;
        let rank = ((seed>>42)&3) as u8;
        let who = [Origin::Device, Origin::Wake, Origin::Tool, Origin::App][rank as usize];
        let mut encoded = Envelope::write(a,b,Some(WallTime(mark)),seed,who);
        let mut dst = [0u8; 64];
        let n = aw_write(a,b,mark,seed,rank,&mut dst).unwrap();
        assert_eq!(&dst[..n as usize],encoded,"iteration {i}");
        let pos = (seed as usize>>16)%encoded.len();
        match i%8 {
            0=>encoded.truncate(pos),
            1=>encoded[4]=raw[2],
            2=>encoded[5..9].copy_from_slice(&raw[1..5]),
            3=>*encoded.last_mut().unwrap()=raw[3],
            4=>encoded.push(raw[0]),
            5=>encoded[pos]^=raw[6],
            6=>encoded[9+a.len()..13+a.len()].copy_from_slice(&raw[2..6]),
            _=>(),
        }
        let wire=aw_read(&encoded).unwrap();
        // A short random sim cannot be a complete save. The original read
        // must classify it only after both sections and the tail validate.
        let Err(why)=Envelope::read::<Tallies>(&encoded, ID, false) else {panic!("unexpected save {encoded:?}")};
        let status = if why.0.starts_with("world envelope is not this host's") {1}
            else if why.0.starts_with("world envelope is damaged") {2}
            else if why.0.starts_with("world envelope has version") {3}
            else {assert!(why.0.starts_with("world envelope holds a save"),"{}",why.0);0};
        assert_eq!(wire.error,status,"iteration {i}: {encoded:?}");
        counts[status as usize]+=1;
        if status==0 {
            let mut rest=&encoded[5..];
            let sim=take_section(&mut rest).unwrap();
            let queue=take_section(&mut rest).unwrap();
            assert_eq!((wire.sim,wire.queue),(sim.len() as u32,queue.len() as u32));
            assert_eq!(wire.mark,u64::from_le_bytes(rest[..8].try_into().unwrap()));
            assert_eq!(wire.away,u64::from_le_bytes(rest[8..16].try_into().unwrap()));
            assert_eq!(wire.origin,rest[16]);
        }
        assert_eq!(aw_valid(&raw).unwrap(),std::str::from_utf8(&raw).is_ok(),"{raw:?}");
        let space=["","\n","\u{2000}","\t"][(seed as usize>>8)&3];
        let text=match i%4 {
            0=>format!("{space}{{{space}}}{space}"),
            1=>format!("{{\"v\":{seed}}}"),
            2=>format!("{space}{{{space}\"v\":\"é🍀\"}}"),
            _=>format!("{{\"v\":[{mark},{{}}]}}{space}"),
        };
        let mut json=[0;128];
        let n=aw_origin(text.as_bytes(),rank,&mut json).unwrap() as usize;
        assert_eq!(&json[..n],with_origin(&text,who).as_bytes(),"iteration {i}: {text}");
        let stem=crate::store::aw_capture_stem(&text);
        let mut path=[0;256];
        let wrote=aw_stem(text.as_bytes(),&mut path).unwrap() as usize;
        assert_eq!(&path[..wrote],stem.as_bytes(),"iteration {i}: {text}");
        let bits=((990+i%72) as u64)<<52 | (seed>>12);
        let seconds=f64::from_bits(bits);
        let expected=std::time::Duration::try_from_secs_f64(seconds).ok().and_then(|d|u64::try_from(d.as_nanos()).ok());
        let t=aw_event(bits).unwrap();
        assert_eq!(t.valid.then_some(t.ns),expected,"iteration {i}: {bits}");
        seen+=1;
    }
    assert!(counts.iter().all(|c| *c>0));
    println!("GENERATED {seen} {counts:?}");
}
