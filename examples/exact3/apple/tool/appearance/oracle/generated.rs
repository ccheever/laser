// Compare each byte-processing entry over the same deterministic stream.
// The fixture lends decoded JSON strings. Arbitrary bytes enter the source
// validator, the control-message check, and the raw raster entry points.
mod k { include!("abi/appearance.rs"); }
include!("contract.rs");
include!("pixels.in");
include!("expectations.in");

fn main() {
    let mut s=0xada22u32;
    let mut counts=[0u32;3];
    let mut checked=0u32;
    let mut census=Vec::new();
    for (_,values) in KINDS {
        census.extend(values.iter().map(|&v|u8::try_from(v).unwrap()));
    }
    for changed in [1,8] {
        census.extend([changed,8]);
        census.extend([0;8]);
        census.push(8);
        census.extend([1;8]);
    }
    let mut image=Pixels{width:3,height:3,channels:3,bytes:vec![0;27]};
    let region=Region{x:0,y:0,w:3,h:3};
    for i in 0..1_000_000u32 {
        let mut input=Vec::new();
        for _ in 0..(i%5) {
            s=s.wrapping_mul(1664525).wrapping_add(1013904223);
            let word=NEEDLES[(s as usize>>16)%NEEDLES.len()].as_bytes();
            input.extend_from_slice(if s&1==1 {word} else {&word[..(s as usize>>8)%word.len()]});
            input.push(s.to_be_bytes()[0]);
        }
        if i%127==0 { input=NEEDLES[..12].join("\n").into_bytes(); }
        if i%257==0 { input.extend_from_slice(b"\n(\0[{}])\r\n"); }
        let expected=violations_of_source(&input);
        assert_eq!(k::at_appearance_contract(&input).unwrap(),expected,"source {i}: {input:?}");
        counts[if expected==8192 {2} else if expected==0 {0} else {1}]+=1;

        let seed=1+i%7;
        let prefix=CASES[seed as usize].1;
        let mut failure=prefix.as_bytes().to_vec();
        if i%3==0 { failure.pop(); }
        failure.extend_from_slice(&input);
        let wanted=std::str::from_utf8(&failure).is_ok_and(|t|t.starts_with(prefix));
        assert_eq!(k::at_appearance_observe(0,seed,0,1,&failure).unwrap(),wanted,"failure {i}: {failure:?}");

        let text=String::from_utf8_lossy(&input);
        let other=if s&1==0 {text.as_bytes()} else {prefix.as_bytes()};
        let mismatch=if text.as_bytes()==other {0} else {5};
        assert_eq!(k::at_appearance_style(0.,0.,1.,1.,2.,2.,2.,0.,false,true,text.as_bytes(),other).unwrap(),
                   mismatch,"style {i}: {text:?} {other:?}");

        let mut fields=census.clone();
        let index=s as usize%fields.len();
        fields[index]=i.to_le_bytes()[0];
        let bit=if index<100 {index/5} else {20+(index-100)/19};
        let errors=if fields==census {0} else {1<<bit};
        assert_eq!(k::at_appearance_census(&fields).unwrap(),errors,"census {i}: {fields:?}");

        image.bytes[12..15].copy_from_slice(&[21,63,106]);
        if i%3!=0 {image.bytes[12+i as usize%3]=s.to_be_bytes()[0];}
        assert_eq!(k::at_appearance_plain(&image.bytes,3,3,3,0,0,3,3).unwrap(),
                   u32::from(region.is_presented(&image)),"pixel {i}: {:?}",image.bytes);
        let mut shifted=[0u8;27];
        shifted.copy_from_slice(&image.bytes);
        shifted[s as usize%27]=i.to_le_bytes()[0];
        let max=image.bytes.iter().zip(shifted).map(|(&a,b)|a.abs_diff(b)).max().unwrap();
        let changed=u32::from(max!=0);
        let mut stats=[0;3];
        assert!(k::at_appearance_raster(&image.bytes,&shifted,1,1,3,3,0.,0.,0,false,&mut stats).unwrap());
        assert_eq!(stats,[u32::from(max),changed,changed],"raster {i}: {:?} {shifted:?}",image.bytes);
        checked+=1;
    }
    assert!(counts.iter().all(|n| *n>0));
    assert_eq!(counts.iter().sum::<u32>(),checked);
    println!("{counts:?}");
}
