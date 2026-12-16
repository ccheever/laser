#[test]
fn public_stretch() {
    for &(rate, expected) in EXPECTED_STRETCH {
        assert_eq!(exact_game_audio_player::stretch(rate), expected);
    }
}

#[test]
fn abi_helpers() {
    use laser_k::*;
    assert_eq!(ply_reserve(48001,60).unwrap(),8010);
    assert!(ply_started(true,3,3,3).unwrap());
    assert!(!ply_started(true,4,3,3).unwrap());
    let mut counts=[0;12];
    let c=ply_player_new(48000,60,2).unwrap();
    assert_eq!(ply_tick(&c,&mut counts,2,0,0,0).unwrap().fade,0);
    assert_eq!(counts[9],2);
    let mut audio=[1.,2.,3.,4.,5.,6.];
    assert_eq!(ply_fast(&mut audio,2).unwrap(),4);
    assert_eq!(&audio[..4], &[1.,2.,5.,6.]);
    let q=PlyRing{capacity:2,head:1,count:1,..Default::default()};
    assert_eq!(ply_slot_capacity().unwrap(),4096);
    let mut meta=[0;6];
    assert_eq!(ply_admit(&q,3,0).unwrap().count,2);
    let mut payload=[0;3];
    assert_eq!(ply_packet_write(&mut meta,&mut payload,0,0,8,b"abc").unwrap(),3);
    assert_eq!(&payload,b"abc");
    let post=ply_post(&PlyRing{capacity:2,..Default::default()},&mut meta,99,b"abc").unwrap();
    assert_eq!((post.action,post.bytes,meta[0]),(1,3,99));
    let mut dst=[0;3];
    assert!(ply_transfer(b"Xabc",1,&mut dst).unwrap());
    assert_eq!(&dst,b"abc");
    let r=ply_pop(&q,&[0;6],1).unwrap();
    assert_eq!((r.count,r.head,r.status),(0,0,0));
    assert_eq!(ply_music_trim(4097,4100).unwrap(),4097);
    let packet=ply_packet_read(&[0,0,0,9,2,5],1).unwrap();
    assert_eq!((packet.arrived,packet.start,packet.end),(9,2,5));
    let b=ply_bridge(10,1,6,3).unwrap();
    assert_eq!((b.tick,b.end,b.request),(11,7,1));
    let m=ply_music_gains(&PlyMusic::default(),0.25,0.5).unwrap();
    assert_eq!((m.bus,m.master),(0.25,0.5));
    for rate in [0,7999,192001,u32::MAX] {
        let mut bytes=[0;96];
        let n=ply_message(3,rate,&[],&mut bytes).unwrap();
        assert_eq!(&bytes[..n as usize],format!("unsupported audio sample rate {rate} Hz; expected 8000..=192000").as_bytes());
    }
    let stream=(1u64<<32)|48000;
    assert_eq!(ply_stream(1,48000).unwrap(),stream);
    assert_eq!(ply_configure(u32::MAX,48000).unwrap(),stream);
    assert_eq!(ply_chunk(513).unwrap(),512);
    assert_eq!(ply_render(1,48000,44100,false).unwrap(),2);
}
