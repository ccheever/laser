// Capture the exact input words as well as the unmodified public reader's answer.
use exact_game_clips::{curves, Kind, Value};
use exact_game_core::math::Quat;
type Row = ([f32; 4], f32, bool);

pub fn cases() -> Vec<Vec<Row>> {
    let raw: [Row; 3] = [
        ([-0.34707603, -0.10069653, -0.7895611, -0.49597552], 0.10574921, false),
        ([0.8923425, 0.03645721, -0.1440142, -0.4262108], 0.8490194, false),
        ([0.55114293, 0.81626123, -0.08959657, 0.14809293], 0.6076888, false),
    ];
    let mut cases = vec![raw.map(|(q,w,s)| (Quat::unpack(q).normalize().pack(),w,s)).to_vec()];
    // Equal diagonals and a negative cross term produce theta = -0.
    cases.push(vec![([1.,0.,0.,0.],1.,false),([-1.,0.,0.,0.],1.,false)]);
    // The audited pair lies between the two proposed tie thresholds.
    // Also bracket the real cutoff and include an exact tie.
    for (x,w) in [(0x3f7ffffb,0x3a449ba6), (0x3f800000,0), (0x3f7ffffe,0x3a03126f),
                  (0x3f7ffffe,0x3a033000), (0x3f7ffffe,0x3a034000)] {
        cases.push(vec![([0.,0.,0.,1.],0.5,false),([f32::from_bits(x),0.,0.,f32::from_bits(w)],0.5,false)]);
    }
    // Dense Gram matrices need more sweeps than repeated, coaxial keys.
    let mut seed = 0x31415926u32;
    let mut unit = || {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for _ in 0..128 {
        cases.push((0..3).map(|_| {
            let q=Quat::unpack([();4].map(|_|2.*unit()-1.)).normalize().pack();
            (q,unit()+0.015625,false)
        }).collect());
    }
    cases
}

pub fn record() {
    let mut data=Vec::new();
    let cases=cases();
    for values in &cases {
        data.push(u8::try_from(values.len()).unwrap());
        for &(q,w,_) in values {
            for v in q.into_iter().chain([w]) {data.extend(v.to_le_bytes());}
        }
        for v in curves::blend(Kind::Rotation,values).unwrap() {data.extend(v.to_le_bytes());}
    }
    super::emit("rotations",&data,cases.len());
}
