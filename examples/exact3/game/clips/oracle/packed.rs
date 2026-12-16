// Store a deterministic key generator's parameters instead of 16.8 MB
// of repeated lane data. The answer comes from the stock public reader.
use exact_game_clips::{curves,Key,Kind};

pub fn record() {
    let n=300_000u32;
    let end=(u64::from(n)-1)*7<<16;
    let positions=[0,1,7<<16,(7<<16)+1,end/2,end-1,end,u64::MAX];
    let mut data=Vec::new();
    for pos in positions {
        let (lanes,steps)=curves::sample(Kind::Number,n as usize,
            |i|Key::linear(i as u32*7,i as f32),pos).unwrap();
        data.extend(n.to_le_bytes());
        data.extend(pos.to_le_bytes());
        for lane in lanes {data.extend(lane.to_le_bytes());}
        data.push(steps as u8);
    }
    super::emit("packed_large",&data,positions.len());
}
