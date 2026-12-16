include!("hosting.rs");
include!("checkpoint.rs");
include!("digest.rs");
use std::path::{Component, Path};

fn carrier(data: &[u8]) -> Option<u32> {
    let s=std::str::from_utf8(data).ok()?;
    let mut parts=Path::new(s).components();
    match (parts.next(),parts.next()) {
        (Some(Component::Normal(_)), None)=>Some(s.split('#').next().unwrap().len() as u32),
        _=>None,
    }
}

fn main() {
    let mut seed=0x43b97b08ec725afd_u64;
    let mut next=|| {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed^(seed>>23)
    };
    let mut names=0;
    let mut accepted=0;
    let mut cases=0;
    let mut matches=0;
    let fragments:[&[u8];14]=[b"web",b"",b".",b"..",b"/",b"#detail",b"//",b"/./",b"\xff",
        b"\x00",b"\r\n","é".as_bytes(),b"\x80",b"engine"];
    let mut data=Vec::new();
    for i in 0..1_000_000 {
        data.clear();
        for _ in 0..next()%9 {
            data.extend(fragments[next() as usize%fragments.len()]);
        }
        if i%4==0 {data.push((i/4) as u8)}
        let want=carrier(&data).unwrap_or(u32::MAX);
        assert_eq!(ffi::ses_host_carrier(&data).unwrap(),want,"{data:?}");
        names+=usize::from(want!=u32::MAX);
        let cut=next() as usize%(data.len()+1);
        let sample=if i%3==0 {&data[cut..]} else {fragments[next() as usize%fragments.len()]};
        let found=sample.is_empty()||data.windows(sample.len()).any(|w|w==sample);
        matches+=usize::from(found);
        assert_eq!(ffi::ses_host_audit(&data,sample).unwrap(),!found,"{data:?} {sample:?}");
        let initial=if i%7==0 {0} else {next()};
        assert_eq!(ffi::ses_host_digest(initial,&data).unwrap(),digest(initial,&data),"{data:?}");
        let count=next() as u32;
        let turns=match i%4 {0=>count as u64,1=>0,2=>next(),_=>next() as u32 as u64};
        let digest=next();
        let id=checkpoint(turns,digest);
        let mut output=[0;37];
        let n=ffi::ses_host_checkpoint(ffi::SesCheckpoint{turns,digest},&mut output).unwrap();
        assert_eq!(&output[..n as usize],id.as_bytes());
        let mut input=id.into_bytes();
        match i%8 {
            0=>input.insert(0,b'+'),
            1=>input.extend(&data),
            2=>{let j=next() as usize%input.len();input[j]=next() as u8;},
            3=>input.truncate(next() as usize%input.len()),
            4=>input=data.clone(),
            _=>(),
        }
        let expected=std::str::from_utf8(&input).ok().and_then(parse_checkpoint)
            .filter(|p|p.0<=count as u64).map_or(u32::MAX,|p|p.0 as u32);
        assert_eq!(ffi::ses_host_known(&input,count).unwrap(),expected,"{input:?}");
        accepted+=usize::from(expected!=u32::MAX);
        cases+=1;
    }
    println!("{cases} {names} {accepted} {matches}");
}
