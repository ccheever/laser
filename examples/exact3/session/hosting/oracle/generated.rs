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

include!("generated_tables.rs");
fn main() {
    let n=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let steps=registry(n);
    let mut matched=0;
    let mut subjects=0;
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
    for i in 0..n {
        data.clear();
        for _ in 0..next()%9 {
            data.extend(fragments[next() as usize%fragments.len()]);
        }
        if i%4==0 {data.push((i/4) as u8)}
        let want=carrier(&data).unwrap_or(u32::MAX);
        assert_eq!(ffi::ses_host_carrier(&data).unwrap(),want,"{data:?}");
        names+=usize::from(want!=u32::MAX);
        matched+=usize::from(tables(i,next(),&data));
        let mut subject=data.clone();
        if i%2==0 {subject.extend(b"/publication")}
        let expected=std::str::from_utf8(&subject).ok().and_then(|s|s.strip_suffix("/publication")).map_or(u32::MAX,|s|s.len() as u32);
        assert_eq!(ffi::ses_host_build(&subject).unwrap(),expected,"{subject:?}");
        subjects+=usize::from(expected!=u32::MAX);
        let detail=String::from_utf8_lossy(&data);
        let mut message=vec![0;detail.len()+160];
        let index=next();
        let size=ffi::ses_host_reason(index,2,5,0,0,0,0,detail.as_bytes(),&mut message).unwrap();
        let want=format!("reply in event {index} replayed as {detail}");
        assert_eq!(&message[..size as usize],want.as_bytes(),"{index} {detail:?}");
        let cut=next() as usize%(data.len()+1);
        use std::os::unix::ffi::OsStrExt;
        let (root,child)=data.split_at(cut);
        let expected=Path::new(std::ffi::OsStr::from_bytes(root)).join(std::ffi::OsStr::from_bytes(child));
        let mut path=vec![0;data.len()+1];
        let size=ffi::ses_hosting_path(root,child,&mut path).unwrap();
        assert_eq!(&path[..size as usize],expected.as_os_str().as_bytes(),"{root:?} {child:?}");
        let sample=if i%3==0 {&data[cut..]} else {fragments[next() as usize%fragments.len()]};
        let found=sample.is_empty()||data.windows(sample.len()).any(|w|w==sample);
        matches+=usize::from(found);
        assert_eq!(ffi::ses_host_audit(&data,sample).unwrap(),!found,"{data:?} {sample:?}");
        let initial=if i%7==0 {0} else {next()};
        assert_eq!(ffi::ses_hosting_digest(initial,&data).unwrap(),digest(initial,&data),"{data:?}");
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
    println!("{cases} {names} {accepted} {matches} {steps} {matched} {subjects}");
}

fn registry(n:usize)->usize {
    let mut steps=0;
    use std::collections::BTreeSet;
    let mut model=BTreeSet::new();
    let mut keys=Vec::new();
    let mut ends=Vec::new();
    let mut seed=0x4fa932e51_u64;
    for _ in 0..n {
        steps+=1;
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let name=format!("engine#{}",(seed>>32)%193);
        let slot=ffi::ses_host_locate(&keys,&ends,name.as_bytes()).unwrap();
        let i=slot as u32;
        assert_eq!(i as usize,model.range(..name.clone()).count());
        assert_eq!(slot>>32,u64::from(model.contains(&name)));
        if seed>>63==0 {
            if model.insert(name.clone()) {
                let count=ends.len() as u32;
                ends.push(0);
                keys.resize(keys.len()+name.len(),0);
                assert!(ffi::ses_host_register(&mut keys,&mut ends,count,i,name.as_bytes()).unwrap());
            }
        } else if model.remove(&name) {
            let n=ffi::ses_host_unregister(&mut keys,&mut ends,i).unwrap();
            assert_eq!(n as usize,name.len());
            ends.pop();
            keys.truncate(keys.len()-n as usize);
        }
        // Exercise insertion and removal even on a duplicate or missed lookup.
        let temporary=format!("engine#{}-{:016x}",seed%193,seed);
        let at=model.range(..temporary.clone()).count() as u32;
        let total=ends.len() as u32;
        ends.push(0);
        keys.resize(keys.len()+temporary.len(),0);
        assert!(ffi::ses_host_register(&mut keys,&mut ends,total,at,temporary.as_bytes()).unwrap(),"{temporary}");
        assert_eq!(ffi::ses_host_locate(&keys,&ends,temporary.as_bytes()).unwrap(),(1u64<<32)|u64::from(at),"{temporary}");
        let removed=ffi::ses_host_unregister(&mut keys,&mut ends,at).unwrap();
        assert_eq!(removed as usize,temporary.len(),"{temporary}");
        ends.pop();
        keys.truncate(keys.len()-removed as usize);
        let mut first=0;
        assert_eq!(ends.len(),model.len());
        for (end,expected) in ends.iter().zip(&model) {
            assert_eq!(&keys[first..*end as usize],expected.as_bytes());
            first=*end as usize;
        }
        assert_eq!(first,keys.len());
    }
    steps
}
