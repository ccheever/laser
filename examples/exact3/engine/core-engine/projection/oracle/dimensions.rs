// Every float position sees both zeroes, both infinities, a NaN, signed
// subnormals and ordinary values before the general bit patterns.
fn check_dimensions(i:u32, state:u32) {
    let values=[0,0x80000000,0x7f800000,0xff800000,0x7fc13672,1,0x80000001,
                0x7f7fffff,1f32.to_bits(),2f32.to_bits()];
    let bits=|n:u32,random:u32|if i<1000 {values[(n%10) as usize]} else {random};
    let w=bits(i,state);
    let h=bits(i/10,state.wrapping_mul(0x9e3779b9).rotate_right(11));
    let frame=bits(i/100,if i%2==0 {w} else {state.rotate_left(9)});
    let (width,height)=(f32::from_bits(w),f32::from_bits(h));
    let valid=width.is_finite() && height.is_finite() && width>0. && height>0.;
    let ok=k::ce_webview_size(9,9,w,h,frame.into()).unwrap();
    assert_eq!(ok,valid && width==f32::from_bits(frame),"web {i} {w:x} {h:x} {frame:x}");
    let empty=i%7==0;
    let span=if empty {0} else {1u64<<32};
    let mut words=[5,5,1,1,1,1,0, 5,1,9,7,span,w.into(),h.into(),7,7,u64::MAX,1,1,span,0,0,0];
    let mut edits=[0;10];
    let verdict=if empty && width==0. && height==0. {2} else if !empty && valid {0} else {16};
    let a=k::ce_image_sizes(&words,b"x",&mut edits).unwrap();
    assert_eq!(a,verdict,"primary {i} {w:x} {h:x}");
    if a==0 {assert_eq!(edits,[1,5,1,1,9,7,5,3,0,1]);}
    words[4]=0;
    edits.fill(0);
    let b=k::ce_image_sizes_for_scene(&words,b"x",&mut edits).unwrap();
    assert_eq!(b,verdict,"companion {i} {w:x} {h:x}");
    if b==0 {assert_eq!(edits,[1,5,1,1,9,7,5,3,0,1]);}
}

fn check_owner() -> usize {
    let mut host=k::host::Session::new(2).unwrap();
    host.create(0).unwrap();
    host.create(1).unwrap();
    let mut sizes=std::collections::BTreeMap::<u32,(u32,u64)>::new();
    let mut seed=0x1f462d1u64;
    let mut result=[0;2];
    let mut count=0;
    for i in 0..100_000 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let id=(seed>>48) as u32%101;
        let generation=(seed>>8) as u32%7;
        let op=(seed as u32>>16)%5;
        let expected=match op {
            0=>sizes.get(&id).copied(),
            1=>{
                sizes.insert(id,(generation,seed));
                assert_eq!(host.exchange(0,1,id,generation,seed,&mut result).unwrap(),0);
                sizes.get(&id).copied()
            },
            2=>sizes.remove(&id),
            3=>{
                let revived=u64::from(id)|(u64::from(generation)<<32);
                assert!(host.retire(0,1,&[],&[revived]).unwrap());
                sizes.retain(|&node,(g,_)|node!=id || *g==generation);
                sizes.get(&id).copied()
            },
            _=>{
                if i%43==0 {
                    let shown=sizes.iter().map(|(&node,&(g,_))|
                        if node%5==id%5 {u64::MAX} else {u64::from(g)}).collect::<Vec<_>>();
                    assert!(host.snapshot(0,&shown).unwrap());
                    sizes.retain(|&node,_|node%5!=id%5);
                }
                sizes.get(&id).copied()
            }
        };
        let status=host.exchange(0,if op==2 {2}else{0},id,0,0,&mut result).unwrap();
        assert_eq!(status,if expected.is_some(){0}else{5},"owner {i} {seed}");
        if let Some((g,bits))=expected {
            assert_eq!(result,[(u64::from(g)<<32)|u64::from(id),bits],"owner {i} {seed}");
        }
        assert_eq!(host.length(0).unwrap() as usize,sizes.len(),"owner {i} {seed}");
        count+=1;
    }
    assert_eq!(host.length(1).unwrap(),0);
    host.destroy(0).unwrap();
    host.create(0).unwrap();
    assert_eq!(host.length(0).unwrap(),0);
    count
}
