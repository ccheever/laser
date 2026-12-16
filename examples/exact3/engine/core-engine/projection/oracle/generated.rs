// Compare the byte boundaries independently of any UI or host callbacks.
mod k {
    include!("abi/projection.rs");
}
fn main() {
    let mut input=[0u8;48];
    let mut state=0x1253002u32;
    let mut draw=|| {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    let mut count=0;
    for i in 0..1_000_000 {
        let n=draw() as usize%49;
        for b in &mut input[..n] {
            *b=(draw()>>24) as u8;
            if i%3==0 {*b&=127;}
        }
        let data=&input[..n];
        let at=match i%7 {0=>0,1=>n,2=>u32::MAX as usize,_=>draw() as usize%48};
        let len=match i%5 {0=>0,1=>n.saturating_sub(at),2=>u32::MAX as usize,_=>draw() as usize%48};
        let text=data.get(at..).and_then(|s|s.get(..len)).and_then(|s|std::str::from_utf8(s).ok());
        let observed=k::ce_image_scroll(true,data,at as u32,len as u32).unwrap();
        assert_eq!(observed,text.is_some(),"scroll {i} {at} {len} {data:?}");
        let other=if i%2==0 {data} else {&data[..n.saturating_sub(1)]};
        let same=k::ce_webview_size_for_source(data,other).unwrap();
        assert_eq!(same,data==other && std::str::from_utf8(data).is_ok(),"source {i} {data:?}");
        let span=(at as u64)|((len as u64)<<32);
        let rows=[5,1,span,0,0,span];
        let mut answer=[0u32;2];
        let verdict=k::ce_image_sizes_raw(5,5,1,&rows,data,&mut answer).unwrap();
        assert_eq!(verdict,if text.is_some(){0}else{16},"raw {i} {at} {len} {data:?}");
        if verdict==0 {assert_eq!(answer,[1,0]);}
        let guarded=k::ce_projection_guard(1,2,data,other).unwrap();
        assert_eq!(guarded,!data.is_empty() && data==other && std::str::from_utf8(data).is_ok(),
                   "back {i} {data:?} {other:?}");
        // Same source on both sides. A positive measurement needs a name.
        // Span refusal precedes publication, even on an otherwise live mount.
        let mut packet=[5,5,1,1,1,1,0, 5,1,9,7,span,1,1,7,7,u64::MAX,1,1,span,0,0,0];
        let mut changes=[0;10];
        let want=if text.is_some_and(|s| !s.is_empty()){0}else{16};
        let got=k::ce_image_sizes(&packet,data,&mut changes).unwrap();
        assert_eq!(got,want,"primary {i} {at} {len} {data:?}");
        if got==0 {assert_eq!(changes,[1,5,1,1,9,7,5,3,0,1],"primary {i} {at} {len} {data:?}");}
        packet[4]=0;
        changes.fill(0);
        let got=k::ce_image_sizes_for_scene(&packet,data,&mut changes).unwrap();
        assert_eq!(got,want,"companion {i} {at} {len} {data:?}");
        if got==0 {assert_eq!(changes,[1,5,1,1,9,7,5,3,0,1],"companion {i} {at} {len} {data:?}");}
        projection_candidate(i as usize,i as u32 ^ 0x6a44,data);
        check_dimensions(i as u32,(i as u32).wrapping_mul(0x43b0d7e5).rotate_right(17));
        count+=1;
    }
    println!("{count} {} {} {} {} {}",check_gaps(),check_owner(),check_epochs(),check_visits(),audit_limits());
}
