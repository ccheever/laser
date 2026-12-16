// Appended in the test-only reference module beside the original game.
#[test]
fn aw_capture_generated() {
    use crate::k::*;
    let mut seed = 0xade1_3051_6162_7173u64;
    println!("ACTIONS {}",aw_generated_keys());
    println!("NUMERIC {}",aw_numeric_cases());
    let mut history=AwHistory::default();
    let mut saved=[AwAnchorRow::default();1];
    let mut last=None;
    let mut seen = 0;
    let mut counts = [0u32; 4];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        crate::ffi::aw_reference_wake(seed);
        aw_generated_history(seed,&mut saved,&mut history,&mut last);
        let raw = seed.to_le_bytes();
        let a = &raw[..(seed%9) as usize];
        let b = &raw[..((seed>>8)%9) as usize];
        let mut copied = [0xa5u8; 8];
        let n = aw_stash(a,&mut copied).unwrap() as usize;
        assert_eq!(&copied[..n],a);
        assert!(copied[n..].iter().all(|&b| b==0xa5));
        if n>0 { assert_eq!(aw_stash(a,&mut copied[..n-1]).unwrap(),0); }
        let mark = seed >> 32;
        let rank = ((seed>>42)&3) as u8;
        let who = [Origin::Device, Origin::Wake, Origin::Tool, Origin::App][rank as usize];
        let mut encoded = Envelope::write(a,b,Some(WallTime(mark)),seed,who);
        let mut dst = [0u8; 64];
        let n = aw_write(a,b,mark,seed,rank,&mut dst).unwrap();
        assert_eq!(&dst[..n as usize],encoded,"iteration {i}");
        let mut meta=[0;30];
        assert_eq!(aw_metadata(a.len() as u64,b.len() as u64,mark,seed,rank,&mut meta).unwrap(),30);
        assert_eq!(crate::aw_assemble(true,[&meta,a,b]),encoded,"split write {i}");
        assert_eq!(crate::aw_assemble(false,[a,b,&meta]),[a,b,&meta[..]].concat(),"message {i}");
        let original=aw_tail(encoded.len() as u64,a.len() as u32,&meta[9..13],&meta[13..]).unwrap();
        assert_eq!((original.error,original.queue,original.mark,original.away,original.origin),
                   (0,b.len() as u32,mark,seed,rank),"split fields {i} {encoded:?}");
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
        let total=encoded.len() as u64;
        let mut split=aw_head(&encoded[..encoded.len().min(9)],total).unwrap();
        if split.error==0 {
            let q=9+split.sim as usize;
            split=aw_tail(total,split.sim,&encoded[q..q+4],&encoded[encoded.len()-17..]).unwrap();
        }
        assert_eq!((split.error,split.sim,split.queue,split.mark,split.away,split.origin),
                   (wire.error,wire.sim,wire.queue,wire.mark,wire.away,wire.origin),"split read {i} {encoded:?}");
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
        // Test both complete and split loans, including arbitrary malformed bytes.
        let mut raw_text=raw.to_vec();
        if i%5==0 {raw_text=text.as_bytes().to_vec();}
        if i%5==1 {raw_text=vec![(i>>3) as u8];}
        if i%5==2 {raw_text.truncate((seed%9) as usize);}
        let mut rest=raw_text.as_slice();
        let mut valid=true;
        loop {
            let more=rest.len()>5;
            let n=aw_utf8_part(&rest[..rest.len().min(6)],more).unwrap();
            if n<0 {valid=false;break;}
            if !more {assert_eq!(n as usize,rest.len());break;}
            assert!(n>0 && n<=5,"{raw_text:?}");
            rest=&rest[n as usize..];
        }
        assert_eq!(valid,std::str::from_utf8(&raw_text).is_ok(),"split {i} {raw_text:?}");
        let lo=match (seed>>15)%10 {
            0=>"\u{1}origin:tool\u{1}",1=>"\u{1}origin:wake\u{1}",2=>"\u{1}origin:device\u{1}",
            3=>"\u{1}origin:\u{1}",4=>"\u{1}origin:tool",5=>"\u{1}origin:other\u{1}",
            6=>"\u{1}origin:Wake\u{1}",7=>"\0\n\u{1}",8=>"\u{1}origin:🪴\u{1}",_=>"",
        };
        let marked=format!("{lo}{text}");
        let (source,body)=Origin::read(&marked);
        let got=aw_post(marked.as_bytes(),rank as u32).unwrap();
        assert_eq!((got.rank as u8,got.body as usize),(origin_byte(who.min(source)),marked.len()-body.len()),"post {i} {marked:?}");
        let mut sample=match i%8 {
            0=>format!("{{\"v\":[{{\"x\":[[],{seed}]}}],\r\n\"y\":\"\\\\\\\"\"}}"),
            1=>String::new(), 2=>format!("{{{space}\u{1}"),3=>format!("[{text}]"),
            4=>format!("{space}{{}}trailing}}{space}"),5=>space.to_owned(),
            6=>format!("{space}{{\"x\":\"🪴\"}}{space}"),_=>text.clone(),
        };
        if i%65536<4 {
            let size=65534+i%65536;
            sample=format!("{{{}}}","a".repeat(size-2));
        }
        let expected=sample.len()<=65536 && sample.trim().starts_with('{') && sample.trim().ends_with('}');
        assert_eq!(aw_object(sample.as_bytes()).unwrap(),expected,"object {i} {sample:?}");
        assert_eq!(aw_open(sample.as_bytes()).unwrap(),!sample.trim().is_empty(),"open {i} {sample:?}");
        let limit=(seed>>24)as usize%(sample.len()+2);
        let mut boundary=sample.len().min(limit);
        while !sample.is_char_boundary(boundary) { boundary-=1; }
        let start=aw_cut(sample.len() as u64,limit as u64).unwrap() as usize;
        let end=sample.len().min(start+4);
        let got=start+aw_prefix(&sample.as_bytes()[start..end],(limit-start) as u64).unwrap() as usize;
        assert_eq!(got,boundary,"prefix {i} {limit} {sample:?}");
        let alternate=if i%3==0 {text.as_str()} else {sample.as_str()};
        let same=text==alternate;
        assert_eq!(aw_mount_match(text.as_bytes(),alternate.as_bytes()).unwrap(),same,"name {i} {text:?} {alternate:?}");
        assert_eq!(aw_keep_key(text.as_bytes(),alternate.as_bytes()).unwrap(),!same,"key {i} {text:?} {alternate:?}");
        assert_eq!(aw_equal(text.as_bytes(),alternate.as_bytes()).unwrap(),same,"slot {i} {text:?} {alternate:?}");
        let topic=match i%4 {0=>"world.say",1=>"world.saY",2=>"world.say\0",_=>sample.as_str()};
        assert_eq!(aw_fixture_message(topic.as_bytes()).unwrap(),topic=="world.say","topic {i} {topic:?}");
        let n=aw_stem_chunk(text.as_bytes(),&mut path).unwrap() as usize;
        assert_eq!(&path[..n],stem.as_bytes(),"stem loan {i} {text:?}");
        seen+=1;
    }
    assert!(counts.iter().all(|c| *c>0));
    let mut scalars=0;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut buf=[0;4];
        let s=ch.encode_utf8(&mut buf);
        assert_eq!(aw_open(s.as_bytes()).unwrap(),!ch.is_whitespace(),"scalar {ch:?}");
        scalars+=1;
    }
    println!("SCALARS {scalars}");
    println!("GENERATED {seen} {counts:?}");
}
