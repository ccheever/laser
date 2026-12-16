use std::hint::black_box;
use std::time::Instant;

pub fn sample(wide: bool) -> (u128, u64, usize) {
    let planes = Planes::new(&[
        1.,0.,0.,0., 0.,1.,0.,0., 0.,0.,1.,0., 0.,0.,0.,1.,
    ]);
    let rows: Vec<_> = (0..CHUNK).map(|i| Entry((u64::from(i)<<31,), i)).collect();
    let bound = |i:u32| {
        let p = Vec3::new(if i%2==0 { 0. } else { 4. },0.,0.5);
        Some(Box3 {lo:p,hi:p})
    };
    let mut boxes = Boxes::default();
    boxes.touch(0,Some(0));
    boxes.clean(0);
    boxes.refit(0,&rows,bound);
    let mut spans = vec![(0,CHUNK)];
    boxes.filter(&mut spans, &planes);
    assert!(spans.iter().copied().eq((0..CHUNK).step_by(2).map(|i| (i,i+1))));
    for at in 0..CHUNK {
        spans.clear();
        spans.push((at,at+1));
        boxes.filter(&mut spans, &planes);
        assert!(spans.iter().copied().eq((at%2==0).then_some((at,at+1))));
    }
    let mut sum = 0u64;
    let start = Instant::now();
    for i in 0..(if wide {64} else {2048}) {
        spans.clear();
        if wide {
            boxes.refit(0,black_box(&rows),bound);
            spans.push((0,CHUNK));
        } else {
            let at = black_box(i%CHUNK);
            spans.push((at,at+1));
        }
        boxes.filter(&mut spans,black_box(&planes));
        for &(a,b) in black_box(&spans) {
            sum = sum.wrapping_mul(31).wrapping_add(u64::from(a)<<32 | u64::from(b));
        }
    }
    let elapsed = start.elapsed().as_nanos();
    let retained = boxes.chunks.capacity()*std::mem::size_of::<ChunkBox>()
        + boxes.chunks[0].rest.capacity()*std::mem::size_of::<Band>()
        + (boxes.output.borrow().capacity()+spans.capacity())*8
        + boxes.dirty.capacity()*4;
    (elapsed,sum,retained)
}

pub fn directory_bytes() -> usize {
    let mut boxes = Boxes::default();
    boxes.touch(0,Some(0));
    boxes.chunks.capacity()*std::mem::size_of::<ChunkBox>()
}
