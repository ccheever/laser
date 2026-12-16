// Equivalent primitive comparisons for the fields of the schema-generated
// Node derive. Keep outputs as words so NaN payloads and zero signs survive.
fn projection_candidate(i:usize, mut seed:u32,data:&[u8]) {
    let specials=[0,0x80000000,0x7f800000,0xff800000,0x7fc00001,0x7f800001,0xff800001,1,0x80000001,0x7f7fffff];
    let mut pairs=[0u32;21];
    pairs[0]=i as u32;
    for col in 0..10 {
        seed=seed.rotate_left(13).wrapping_mul(0x9e3779b9);
        let pattern=if (4..8).contains(&col) && i%4!=3 {specials[(i/4+col)%specials.len()]} else {seed};
        pairs[col+1]=pattern;
        pairs[col+11]=pattern;
    }
    if i%2==1 {pairs[11+i%10]^=if i%3==0 {1<<31}else{1};}
    let changed=(0..10).any(|c|{
        let (a,b)=(pairs[1+c],pairs[11+c]);
        if (4..8).contains(&c){f32::from_bits(a)!=f32::from_bits(b)} else {a!=b}
    });
    let mut words=[0;11];
    let n=k::ce_projection_stage_edits(&pairs,&mut words).unwrap();
    assert_eq!(n,changed as u32,"staged {i} {pairs:?}");
    if changed {
        assert_eq!(words[0],pairs[0]);
        assert_eq!(&words[1..],&pairs[11..],"frame {i} {pairs:?}");
    }
    let place=if i%8<3 {b"".as_slice()} else if i%8==3 {b"root".as_slice()} else {data};
    let shortcut=if i%4==1 {data} else if i%3==1 {b":\n".as_slice()} else {b"".as_slice()};
    let label=if i%2==0 {data} else {b"".as_slice()};
    let fallback=if i%4>=2 {data} else {b"default".as_slice()};
    let mut dst=[0;180];
    let got=k::ce_projection_command(place,shortcut,label,fallback,&mut dst).unwrap();
    if place.is_empty() && shortcut.is_empty(){assert_eq!(got,0);return;}
    let title=if label.is_empty(){fallback}else{label};
    let s=std::str::from_utf8;
    if let (Ok(menu_placement),Ok(key_shortcuts),Ok(title))=(s(place),s(shortcut),s(title)){
        let spec=original_spec(menu_placement,key_shortcuts,title);
        assert_eq!(got as usize,spec.len(),"command {i} {data:?}");
        assert_eq!(&dst[..got as usize],spec.as_bytes(),"command {i} {data:?}");
    }else{assert_eq!(got,u32::MAX,"command {i} {data:?}");}
}
