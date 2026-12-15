use exact_game_audio_player::*;
fn main(){
    extra();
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
