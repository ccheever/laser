use exact_game_audio_player::*;
fn main(){
    slots();extra();clocks();callback();text_digest();handoff();admission();controls();
    let mut seed=33u32;
    for rate in [0,1,999,1000,1999,2000,8000,24000,44100,48000,192000,u32::MAX]
        .into_iter().chain((0..16).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed})) {
        println!("ply_stretch({rate})=={}",stretch(rate));
    }
}

fn extra(){
    use exact_game_host::AudioPull;
    use exact_game_audio::Audio;
    let q=BatchQueue::new(2);
    for (i,bytes) in [0,65537,3,3,3].into_iter().enumerate(){
        let tag=match q.try_push(i as u64,&vec![1;bytes]){
            Ok(())=>0,Err(HandoffError::Empty)=>1,Err(HandoffError::Oversized{..})=>2,Err(HandoffError::Full)=>3
        };
        println!("ply_check_queue(step: {i}, status: {tag}, count: {}, dropped: {})",q.len(),q.dropped());
    }
    let mut player=Player::new(48000,60,2,false);
    for level in [0,1,999,1000,1001,65535] {
        println!("(ply_volume(level: {level}, stopped: false)<=1000)=={}",player.set_master_volume(level).is_ok());
    }
    for n in [0,1,17,513]{
        let mut p=Player::new(48000,60,2,false);
        p.paused=1;
        p.render(n);
        println!("ply_silence(n: {n}, idle: {}, digest: {})",p.counter(Count::Idle),p.counter(Count::Digest));
    }
    let bank=Audio::default().encode();
    let node=AudioRenderNode::new(bank,60,2,false).unwrap();
    for rate in [48000,48000,44100,24000,7999,192001] {
        let old=node.generation();
        let result=node.configure(rate);
        let state=node.sender().stream_state();
        let packed=if result.is_ok(){(state.generation as u64)<<32|state.sample_rate_hz as u64}else{0};
        println!("ply_configure(previous: {old}, rate: {rate})=={packed}");
    }
}

fn clocks(){
    use exact_game_audio::{Audio,Stream,encode};
    use exact_game_core::Tick;
    for (start,hz) in [(0,100),( (1u64<<53)+7,100),(0,1000)] {
        for (held,delay,lead) in [(true,2,0),(true,2,1),(false,2,1),(false,2,2),
            (false,2,3),(false,2,4),(false,2,6),(false,2,7),(false,2,10),
            (false,2,11),(false,2,50),(false,0,0)] {
            let mut p=Player::new(8000,hz,delay,held);
            p.input=Audio::default().encode();
            assert_eq!(p.open(),0);
            let mut stream=Stream::begin(1,Tick(start),8000,hz);
            p.input=encode(&stream.batch([]));
            assert_eq!(p.push(start+lead),0);
            p.render(1);
            let a=p.all();

            println!("ply_clock_case(hz: {hz}, refused: {}, start: {start}, lead: {lead}, held: {held}, delay: {delay}, next: {}, ticks: {}, skipped: {}, resyncs: {}, shrunk: {}, starved: {}, bucket: {})",
                a[13],a[15],a[1],a[8],a[7],a[6],a[2],a[18..].iter().enumerate().map(|(i,n)|(i as u64+1)*n).sum::<u64>());
        }
    }
}

fn callback(){
    use exact_game_host::AudioPull;
    use exact_game_audio::Audio;
    let node=AudioRenderNode::new(Audio::default().encode(),60,2,true).unwrap();
    for active in [0,48000] {
        if active!=0 {node.configure(active).unwrap();}
        for rate in [44100,48000] {
            for n in [0,1,512,513,1030] {
                let before=node.rendered_frames();
                let mut samples=vec![0.75;n*2+1];
                let code=node.render_interleaved_realtime(&mut samples,rate);
                assert!(samples.iter().all(|x|*x==0.0));
                println!("ply_callback_case(active: {active}, rate: {rate}, n: {n}, outcome: {code}, rendered: {})",node.rendered_frames()-before);
            }
        }
    }
    let sender=node.sender();
    for g in [0,1,2,u32::MAX] {
        let accepted=sender.try_push_for_generation(g,1,&[1]).is_ok();
        println!("ply_generation(current: {}, expected: {g})=={accepted}",node.generation());
    }
}

fn text_digest(){
    use exact_game_core::data::{Hasher,variant_fingerprint};
    let bytes=|s:&[u8]|s.iter().map(|v|format!("\\x{v:02x}")).collect::<String>();
    for (name,variant) in [(&b"walk"[..],&b"fast"[..]),(b"",b""),
                            ("音".as_bytes(),"🎵".as_bytes()),(b"\x80",b"ok"),(b"ok",b"\xf0\x9f")] {
        let expected=match (std::str::from_utf8(name),std::str::from_utf8(variant)) {
            (Ok(n),Ok(v))=>variant_fingerprint(n,v), _=>0,
        };
        println!("gd_variant_fingerprint(name: b\"{}\", variant: b\"{}\")=={expected}",bytes(name),bytes(variant));
    }
    for raw in [&b""[..],b"player","音🎵".as_bytes(),b"\xe0\x80\x80",b"\xf0\x9f"] {
        let mut h=Hasher::new();
        if let Ok(s)=std::str::from_utf8(raw){h.str(s);}
        let data=raw.iter().map(|v|format!("\\x{v:02x}")).collect::<String>();
        println!("gd_finish(v: gd_hash_str(v: gd_hasher(), data: b\"{data}\", rounds: 1), rounds: 1, final_rounds: 3)=={}",h.finish());
    }
}

fn handoff() {
    for cap in [0,1,2,31,32,33,usize::MAX] {
        let q=BatchQueue::new(cap);
        let mut p=Player::new(8000,60,2,true);
        for i in 0..35 {
            let _=q.try_push(i,&[i as u8,0xff]);
        }
        let count=q.len();
        let applied=q.drain_into(&mut p);
        println!("ply_packets(cap: {cap}, count: {count}, dropped: {}, applied: {applied}, last: {}, empty: {})",
            q.dropped(),p.input[0],q.is_empty());
    }
    for size in [0,1,65535,65536,65537] {
        let q=BatchQueue::new(1);
        let (status,actual,limit)=match q.try_push(1,&vec![0;size]) {
            Ok(())=>(0,size,MAX_BATCH_BYTES),
            Err(HandoffError::Empty)=>(1,size,MAX_BATCH_BYTES),
            Err(HandoffError::Oversized{bytes,max})=>(2,bytes,max),
            _=>unreachable!()
        };
        println!("ply_packet_size(n: {size}, status: {status}, actual: {actual}, limit: {limit})");
    }
}

fn admission(){
    use exact_game_audio::{Audio,Stream,encode};
    use exact_game_core::Tick;
    for opened in [false,true] {for plain in [false,true] {for valid in [false,true] {
        let mut p=Player::new(8000,60,2,true);
        p.input=Audio::default().encode();
        if opened {assert_eq!(if plain {p.open_plain()} else {p.open()},0);}
        let batch=Stream::begin(1,Tick(0),8000,60).batch([]);
        p.input=if valid {encode(&batch)} else {vec![255;40]};
        let raw:String=p.input.iter().map(|b|format!("\\x{b:02x}")).collect();
        let n=if valid {batch.commands.len()} else {0};
        println!("ply_push_vector(opened: {opened}, plain: {plain}, valid: {valid}, code: {}, sample: b\"{raw}\", commands: {n})",p.push(1));
    }}}
}

fn controls(){
    use exact_game_audio::Audio;
    use exact_game_host::AudioPull;
    for hz in [0,60] {for valid in [false,true] {
        let bank=if valid {Audio::default().encode()} else {vec![1]};
        let result=AudioRenderNode::new(bank,hz,2,false);
        println!("(ply_node(hz: {hz}, invalid: {})==0)=={}",!valid,result.is_ok());
    }}
    let n=AudioRenderNode::new(Audio::default().encode(),60,2,false).unwrap();
    for (bit,paused) in [(8,true),(1,true),(8,false),(1<<31,true),(u32::MAX,false)] {
        let old=n.pause_bits();
        n.set_pause_bit(bit,paused);
        println!("ply_pause_case(old: {old}, bit: {bit}, paused: {paused})=={}",n.pause_bits());
    }
    for rate in [0,7999,8000,8000,192000,192001] {
        let previous=n.generation();
        let ok=n.configure(rate).is_ok();
        let state=n.sender().stream_state();
        println!("ply_control_case(previous: {previous}, rate: {rate}, ok: {ok}, generation: {}, active: {})",state.generation,state.sample_rate_hz);
    }
    for (l,r) in [(0,0),(1,0),(2,4),(7,4),(1025,1024)] {
        let mut left=vec![1.0;l];
        let mut right=vec![1.0;r];
        let start=n.rendered_frames();
        assert_eq!(n.render_planar_realtime(&mut left,&mut right,192000),0);
        assert!(left.iter().chain(&right).all(|v|*v==0.0));
        println!("ply_layout(left: {l}, right: {r}, planar: true)=={}",n.rendered_frames()-start);
    }
}

fn slots(){
    for n in [0u32,1,1024,1025,1026,1027,u32::MAX] {
        let node=AudioRenderNode::new(exact_game_audio::Audio::default().encode(),60,2,true).unwrap();
        let sender=node.sender();
        let mut packet=[0u8;1058];
        packet[28..32].copy_from_slice(&n.to_le_bytes());
        let status=match sender.try_push(u64::MAX,&packet) {
            Ok(())=>0,Err(HandoffError::Full)=>3,Err(e)=>panic!("{e:?}")
        };
        println!("ply_slots(n: {n}, status: {status}, dropped: {})",sender.dropped());
    }
}
