// The pinned Rust definitions of digest, parse_checkpoint, MountKey and
// delta are supplied above. No dependency on the linked session overlay.
use std::collections::{BTreeMap, BTreeSet};
use std::hint::black_box;
use reference::MountKey;

fn random(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *state
}

fn text_cases(i: usize, word: u64) -> Vec<u8> {
    let n = word as u32;
    match i % 23 {
        0 => Vec::new(),
        1 => vec![(i / 23) as u8],
        2 => format!("node +{n}").into_bytes(),
        3 => format!("+{word}.+{n:X}").into_bytes(),
        4 => format!("node {}", u64::from(n)+0x1_0000_0000).into_bytes(),
        5 => format!("{n}").into_bytes(),
        6 => format!("{word}.{n:016x}").into_bytes(),
        7 => format!("18446744073709551616.{word:x}").into_bytes(),
        8 => format!("{word}.1{n:016X}").into_bytes(),
        9 => format!("000{word}.000{word:X}").into_bytes(),
        10 => format!("{n}.").into_bytes(),
        11 => b"row_gap".to_vec(),
        12 => b"call".to_vec(),
        13 => format!("node {n}\u{0}").into_bytes(),
        14 => format!("{}.{}", n, "\n").into_bytes(),
        15 => format!("node -{n}").into_bytes(),
        16 => format!("node {n}é").into_bytes(),
        17 => format!("+.{}",n).into_bytes(),
        18 => format!("row_gap[{word:?}]\n").into_bytes(),
        19 => format!("node 0{n}").into_bytes(),
        20 => format!("{n}.-0").into_bytes(),
        21 => format!("{n}.{:x}.{}",word,n).into_bytes(),
        _ => word.to_be_bytes().to_vec(),
    }
}

fn bytes(i: usize, seed: u64, data: &[u8]) {
    use resident_k::*;
    let utf = std::str::from_utf8(data).ok();
    let mut dst = [0;2];
    let valid = sa_parse(data,&mut dst).unwrap();
    assert_eq!(valid.then_some((dst[0],dst[1])), utf.and_then(parse_checkpoint), "parse {i} {data:?}");
    let selector = utf.map_or(4294967297, |target| selector_id(target).map_or(4294967296, u64::from));
    assert_eq!(ses_resident_selector(data).unwrap(), selector, "selector {i} {data:?}");
    assert_eq!(ses_resident_is_call(data).unwrap(), data==b"call", "method {i} {data:?}");
    assert_eq!(ses_resident_needs_layout(data).unwrap(), data==b"row_gap", "layout {i} {data:?}");
    let other = if i&1==0 { data } else { &data[data.len().min(1)..] };
    let (selected,tracked,readable) = (i&2!=0,i&4!=0,i&8!=0);
    assert_eq!(ses_resident_file_check(selected,tracked,readable,data,other).unwrap(),
        !selected || !tracked || (readable && data==other), "file {i} {data:?}");
    let file=SesResidentFile {path:u32::from(tracked),opened:u32::from(i&16!=0),
        written:u32::from(i&32!=0),external:u32::from(i&64!=0)};
    let code = if !selected {0} else if !tracked || i&80==0 {1}
        else if i&64!=0 || i&32==0 || !readable || data!=other {2} else {0};
    assert_eq!(ses_resident_preimage(file,selected,readable,data,other).unwrap(),code,
               "preimage {i} {data:?}");
    let expected = digest(seed, data);
    assert_eq!(ses_resident_digest(seed,data).unwrap(), expected, "digest {i} {data:?}");
    let (event,clock,refused) = (i&1!=0,i&2!=0,i&4!=0);
    let point = ses_resident_advance(3,seed,event,clock,refused,data).unwrap();
    let original = if event && !clock && refused { (3,seed) } else { (4,expected) };
    assert_eq!((point.turns,point.digest),original,"advance {i} {data:?}");
    let mut actor=ses_state_new(1).unwrap();
    actor.tip=SesCheckpoint {turns:3,digest:seed};
    let mut journal=[SesResidentTurn::default()];
    let mut reply=1;
    let tag=if event {1} else {3};
    let take=!event && i&8!=0;
    let result=ses_resident_absorb(&mut actor,&mut journal,SesEntry{tag,..Default::default()},
        seed,if i&8!=0 {seed} else {!seed},&mut reply,clock,refused,data,SesMounts::default()).unwrap();
    assert_eq!((result,actor.state.journal,actor.tip.turns,actor.tip.digest),(0,1,original.0,original.1),
        "absorb {i} {data:?}");
    assert_eq!((journal[0].reply,reply),(take as u32,(!take) as u32),"delivery {i} {seed}");
    let row=[SesResidentMountKey{address:seed,keys:SesSpan{first:0,count:1}}];
    let spans=[SesSpan{first:0,count:data.len() as u32}];
    let valid_key=ses_resident_mount_delta(&row,0,&spans,data,&mut [0],&mut []).unwrap();
    assert_eq!((valid_key.ended,valid_key.added),(utf.is_some() as u8,utf.is_some() as u32),
        "mount utf8 {i} {data:?}");
    let reset=i%5==0;
    let board=i%3==0;
    let call=SesResidentCall {entry:SesBetween{tag:if reset {2}else{0}, ..Default::default()},
        op:if board {5}else{17}, size:data.len() as u32,..Default::default()};
    let p=ses_resident_checkpoint(0,seed,&[call],1,data).unwrap();
    let moves=u64::from(!reset && board);
    assert_eq!((p.turns,p.digest),(moves,if reset {seed}else{expected}),"checkpoint {i} {data:?}");
    let found=ses_resident_locate(&[SesCheckpoint{turns:0,digest:seed}],&[call],data,moves,1,false,0,0).unwrap();
    assert_eq!((found.found,found.n,found.cursor,found.selected),(1,0,1,0),"locate {i} {data:?}");
}

fn scenes(i: usize, word: u64) {
    let key = |j: usize| {
        let bits = word.rotate_left((j*11) as u32);
        let keys = match bits%9 {
            0 => vec![],
            1 => vec![String::new()],
            2 => vec!["a".into(),"b".into()],
            3 => vec!["ab".into()],
            4 => vec!["a".into()],
            5 => vec![format!("{bits}\n"),"\0".into()],
            6 => vec!["🦀".into(), "é".into()],
            7 => vec!["a".into(),String::new()],
            _ => vec![format!("{:x}",bits&15)],
        };
        MountKey { address: if bits&8==0 {bits>>62} else {bits&3}, keys }
    };
    let mut left:Vec<_>=(0..i%6).map(key).collect();
    let mut right:Vec<_>=(1..1+(i/6)%6).rev().map(key).collect();
    if i%11==0 { left.push(key(0)); right.push(key(0)); }
    if i%17==0 { right.push(key(1)); right.push(key(1)); }
    let a=left.iter().cloned().collect();
    let b=right.iter().cloned().collect();
    let expected=reference::delta(&a,&b);
    assert_eq!(adapter::delta(&left,&right),expected,"mount delta {i} {left:?} {right:?}");
}

fn main() {
    let limit:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed=0xf58a_c9bc_12b5_3d71;
    let mut index=ResidentIndex::default();
    let mut set=BTreeSet::new();
    let mut map=ResidentPayloads::<u64>::default();
    let mut reference=BTreeMap::new();
    let mut queue=ResidentQueue::default();
    let mut fifo=Vec::new();
    let mut engines=resident_k::ses_resident_engines(17).unwrap();
    let mut generation=1;
    let mut checked=0;
    let special=[0,0x80000000,0x7f800000,0xff800000,0x7fc01234,1,0x80000001,0x7f7fffff,0x3f800000];
    let mut floats=0;
    for i in 0..limit {
        let word=random(&mut seed);
        bytes(i,if i%31==0 {0} else {word},&text_cases(i,word));
        scenes(i,word);
        registry_trace(&mut engines,&mut generation,i,word);
        for axis in 0..3 {
            let mut f=[1f32.to_bits();3];
            f[axis]=if i<special.len(){special[i]}else{random(&mut seed) as u32};
            let valid=f.map(f32::from_bits).iter().all(|x| x.is_finite() && *x>0.);
            assert_eq!(resident_k::ses_resident_viewport(f[0],f[1],f[2]).unwrap(),valid,"viewport {i} {f:x?}");
            floats+=1;
        }
        let t=match i%37 {0=>u64::MAX,1=>0,_=>word>>55};
        match (word>>29)%7 {
            0 | 1 | 2 => {
                assert_eq!(index.insert(t),set.insert(t),"insert {i} {t}");
                map.insert(t,word);
                reference.insert(t,word);
            }
            3 => {
                assert_eq!(index.remove(&t),set.remove(&t),"erase {i} {t}");
                assert_eq!(map.remove(&t),reference.remove(&t),"release {i} {t}");
            }
            4 => {queue.append(&[t,word]); fifo.extend([t,word]);}
            5 if i%29==0 => {assert_eq!(queue.drain(),std::mem::take(&mut fifo),"drain {i}");}
            _ => {}
        }
        if i%257==0 {
            let keep:Vec<_>=set.iter().copied().filter(|x| x&3!=word&3).collect();
            index.retain_keys(&keep);
            map.retain_keys(&keep);
            set.retain(|x|x&3!=word&3);
            reference.retain(|x,_|x&3!=word&3);
            assert!(index.iter().eq(set.iter().copied()),"set iteration {i}");
            assert_eq!(index.keys(),set.iter().copied().collect::<Vec<_>>(),"keys {i}");
            for (k,v) in &reference {assert_eq!(map.get(k),Some(v),"kept {i} {k}");}
        }
        assert_eq!(index.len(),set.len(),"size {i}");
        assert_eq!(index.contains(&t),set.contains(&t),"lookup {i} {t}");
        assert_eq!(map.get(&t),reference.get(&t),"map {i} {t}");
        checked+=1;
    }
    let large=vec![b'0';1<<20];
    bytes(checked,black_box(1),&large);
    println!("{} {} {}",checked, floats, large.len());
}

// A deterministic reference for the two-slot lifetime protocol. These
// are generated host outcomes, not a million CoreEngine compilations.
fn registry_trace(e: &mut resident_k::SesResidentEngines, generation: &mut u64,
                  i: usize, word: u64) {
    use resident_k::*;
    let live = 2 - (*generation % 2) as u32;
    let serial = 2*i as u64 + 1;
    let post = ses_resident_post(e, 1).unwrap();
    assert_eq!((post.epoch,post.serial,post.resource),(*generation, i as u64+1, live));
    let verdict = (word as u32) | 1;
    assert_eq!(ses_resident_posted(e, &post, verdict).unwrap(), verdict);
    assert!(ses_resident_consumed(e, post.serial, verdict).unwrap());
    let make = ses_resident_make(e, word as u32).unwrap();
    assert_eq!((make.epoch,make.serial,make.payload),(*generation,serial,word as u32));
    let made = word >> 61 != 0;
    assert!(ses_resident_made(e,&make,made).unwrap());
    if !made {
        assert_eq!((e.registry.live,e.registry.next,e.registry.candidate),(live,serial+1,0));
        return;
    }
    let left = word.to_le_bytes();
    let mut right = left;
    if word & 0x3000 == 0 {right[(word as usize >> 7) & 7] ^= 1;}
    let typed = word & 0x30000 != 0;
    let same = left == right && typed;
    assert!(ses_resident_lend(e,serial).unwrap());
    assert_eq!(ses_resident_compare_loan(e,serial,&left,&right,typed).unwrap(),same);
    let ok = word & 0xc00 != 0;
    let reset = word & 256 != 0;
    let mut between = [SesResidentCall::default(); 2];
    let decision = ses_resident_publish(e,serial,2,2,1,1,SesCheckpoint{turns:1,digest:word},
        &SesRevisions{engine:1,applied:1,presented:1},ok,reset,&mut between).unwrap();
    let accepted = same && ok;
    assert_eq!(decision.code,if accepted {0} else {5});
    let (retired,epoch) = if accepted {(live,*generation)} else {(3-live,*generation+1)};
    assert_eq!((decision.release.resource,decision.release.epoch,decision.release.serial),(retired,epoch,serial+1));
    if accepted {
        *generation+=1;
        assert_eq!(e.actor.state.between,1+u32::from(reset));
        assert_eq!(e.actor.seen.presented,u64::from(!reset));
        assert_eq!(e.actor.tip.digest,word);
    }
    assert_eq!((e.registry.live,e.registry.generation),(3-retired,*generation));
    assert!(ses_resident_dropped(e,&decision.release).unwrap());
}
