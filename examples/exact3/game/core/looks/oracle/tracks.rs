use exact_game_core::{Curve,Phase,Tick,Track,TrackFault,Owner};
pub fn record() {
    use Curve::*;
    for (i,curve) in [Linear,EaseIn,EaseOut,EaseInOut,Step].into_iter().enumerate(){
        for (start,ticks,bits,tick,phase) in [(0,0,0,0,0.0f32),(3,8,1,1,0.5),(9,2,65535,9,0.5),
            (u32::MAX as u64,7,128,4294967296,0.123456),(u64::MAX-2,2,1,u64::MAX,0.),
            (0,u32::MAX,0,4294967294,0.25),(0,1,0,u64::MAX,0.),(u64::MAX,0,0,u64::MAX,0.)] {
            let t=Track{value:-2.5f32,target:7.,start:Tick(start),phase:Phase::from_bits(bits),ticks,curve};
            let now=Tick(tick);
            let ret=t.retarget(now,Phase::from_bits(32768),1.0,3);
            println!("T {i} {start} {ticks} {bits} {tick} {} {} {} {} {} {} {} {}",phase.to_bits(),t.ends().0,
                u32::from(t.deadline().is_some()),t.at(now,phase).to_bits(),t.at_fraction(now,phase).to_bits(),
                t.at_seeded(now,phase,TrackFault::FloatBoundary).to_bits(),t.at_seeded(now,phase,TrackFault::ZeroDurationValue).to_bits(),ret.value.to_bits());
        }
    }
    for key in [b"\x03\x00\x00\x00hud\xff\xff\xff\xff!".as_slice(), b"\x03\x00\x00\x00hui\x00\x00\x00\x00",b"\xff\xff\xff\xffaaaa",b"",b"\x03\x00\x00\x00hud\x00"] {
        let o=Owner::Instance{scope:(0,1),key:key.into()};
        println!("O {} {}",key.iter().map(|b|format!("\\x{b:02x}")).collect::<String>().len()/4,o.ordered_ordinal("hud").map_or(0,|x|4294967296+u64::from(x)));
        println!("K b\"{}\"",key.iter().map(|b|format!("\\x{b:02x}")).collect::<String>());
    }
}
pub fn boundary() {
    for key in [b"\x03\x00\x00\x00hud\x00\x00\x00".as_slice(), b"\x03\x00\x00\x00hud\x01\x00\x00\x00"] {
        let o=Owner::Instance{scope:(0,1),key:key.into()};
        println!("O {} {}",key.len(),o.ordered_ordinal("hud").map_or(0,|x|4294967296+u64::from(x)));
        println!("K b\"{}\"",key.iter().map(|b|format!("\\x{b:02x}")).collect::<String>());
    }
}

pub fn fields() {
    for curve in [Curve::Linear,Curve::EaseIn,Curve::EaseOut,Curve::EaseInOut,Curve::Step] {
        let t=Track{value:[0u8,100,255,1],target:[255,250,0,45],start:Tick(2),phase:Phase::from_bits(0),ticks:4,curve};
        for tick in 1..=7 {
            let colour=u32::from_le_bytes(t.at(Tick(tick),0.0));
            println!("F {} {tick} {} {} {colour}",curve as u32,u32::from_le_bytes(t.value),u32::from_le_bytes(t.target));
        }
    }
}
