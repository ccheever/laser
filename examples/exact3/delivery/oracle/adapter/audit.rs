// Independent large-set and byte-reader checks against Rust.
use super::{assets,collection,faults,stock,Seed,admission,digest_name};
use std::io::{Cursor,Seek,SeekFrom};

pub(super) fn readers(counts:&mut [usize],accepted:&mut [usize]) -> usize {
    let mut random=Seed(0x4393_0023_6829_ae93);
    for i in 0..1_000_000 {
        let n=[63,64,64,64,65][i%5];
        let mut bytes=[0;65];
        for byte in &mut bytes {
            *byte=b"0123456789abcdef"[random.next()%16];
        }
        if i%3!=0 {
            let at=if i%2==0 {n-1} else {random.next()%n};
            bytes[at]=random.next() as u8;
        }
        let name=&bytes[..n];
        let want=std::str::from_utf8(name).map(digest_name).unwrap_or(false);
        assert_eq!(collection::del_digest_name(name).unwrap(),want,"{i} {name:?}");
        counts[8]+=1;
        accepted[7]+=want as usize;
        let (pos,distance,mode)=match i%7 {
            0=>(10,-10,1),1=>(10,-10,2),2=>(u64::MAX,1,1),
            3=>(random.next() as u64,i64::MIN,1),
            _=>(random.next() as u64,random.next() as i64,(i%3) as u32),
        };
        let mut cursor=Cursor::new([0u8;10]);
        cursor.set_position(pos);
        let ok=cursor.seek(match mode {
            0=>SeekFrom::Start(distance as u64),
            1=>SeekFrom::Current(distance),
            _=>SeekFrom::End(distance),
        }).is_ok();
        let mut at=[pos];
        let magnitude=if mode==0 {distance as u64} else {distance.unsigned_abs()};
        let result=assets::del_seek(&mut at,10,mode,magnitude,mode!=0 && distance<0).unwrap();
        assert_eq!((result,at[0]),(ok,cursor.position()),"{i} {pos} {mode} {distance}");
        counts[9]+=1;
        accepted[8]+=ok as usize;
        let a=&bytes[..i%66];
        let b=if i%3==0 {a} else {&bytes[1..]};
        let c=if i%2==0 {a} else {&bytes[..2]};
        let expected=if a!=b {1} else if a!=c {2} else {0};
        assert_eq!(faults::del_identity(a,a,b,c).unwrap(),expected,"{i} {a:?} {b:?} {c:?}");
        counts[10]+=1;
        accepted[9]+=(expected==0) as usize;
    }
    let mut scalars=0;
    for c in char::MIN..=char::MAX {
        let mut bytes=[0u8;4];
        let s=c.encode_utf8(&mut bytes);
        for (upper,want) in [(true,s.to_uppercase()),(false,s.to_lowercase())] {
            let mut out=[0u8;16];
            let n=faults::base_case(s.as_bytes(),upper,&mut out).unwrap();
            assert_eq!(n,want.len() as i64,"{c:?} {upper}");
            assert_eq!(&out[..n as usize],want.as_bytes(),"{c:?} {upper}");
        }
        scalars+=1;
    }
    scalars
}

pub(super) fn indexes() -> Vec<[u64;6]> {
    use std::{collections::BTreeMap,time::Instant};
    let mut samples=Vec::new();
    for n in [2000usize,4000,8000,16000] {
        let mut hashes=Vec::new();
        let mut lengths=Vec::new();
        let mut tables=BTreeMap::new();
        let mut names=Vec::new();
        let mut ends=Vec::new();
        for i in 0..n {
            let mut row=[0u8;32];
            row[..8].copy_from_slice(&((n-i) as u64).to_be_bytes());
            hashes.extend(row);
            lengths.push(i as u64);
            let name=format!("k{i:05}");
            names.extend(name.as_bytes());
            ends.push(u32::try_from(names.len()).unwrap());
            tables.insert(name,"digest".to_string());
        }
        let start=Instant::now();
        let reference:BTreeMap<_,_>=hashes.chunks_exact(32).enumerate().map(|(i,d)|(d,i)).collect();
        let reference_ns=start.elapsed().as_nanos() as u64;
        let mut dst=vec![0;n*32];
        let mut state=[0;2];
        let start=Instant::now();
        assert_eq!(collection::del_union(&mut dst,&mut state,&hashes).unwrap(),1);
        let union=start.elapsed().as_nanos() as u64;
        assert_eq!(state,[u32::try_from(n).unwrap(),0]);
        assert!(reference.keys().copied().eq(dst.chunks_exact(32)));
        let mut order=vec![0;2*n+1];
        let start=Instant::now();
        assert_eq!(delivery_k::manifest::del_insert(&hashes,&lengths,&mut order).unwrap(),0);
        let insert=start.elapsed().as_nanos() as u64;
        assert_eq!(order[2*n] as usize,n);
        assert!(order[..n].iter().map(|&i|i as usize).eq(reference.values().copied()));
        let start=Instant::now();
        for (i,key) in tables.keys().enumerate() {
            assert_eq!(assets::del_asset_lookup(&names,&ends,key.as_bytes()).unwrap() as usize,i);
        }
        let lookup=start.elapsed().as_nanos() as u64;
        let host=stock::PlanFormatContract{format_version:7,core_digest:"".into(),
            admitted_tables_mask:"0".into(),optional_table_digests:tables.clone()};
        let req=stock::PlanTableRequirements{format_version:7,core_digest:"".into(),
            required_tables_mask:"0".into(),optional_table_digests:tables};
        let want=stock::check_plan_format_contract(&host,&req);
        let start=Instant::now();
        assert_eq!(admission::check_plan_format_contract(&host,&req),want);
        samples.push([n as u64,reference_ns,union,insert,lookup,start.elapsed().as_nanos() as u64]);
    }
    samples
}

// Mixed-length lookups, including prefixes, and small multi-batch sets
// with colliding 31-byte prefixes complement the large throughput samples.
pub(super) fn small_indexes(counts:&mut [usize],accepted:&mut [usize]) {
    use std::collections::{BTreeMap,BTreeSet};
    let mut random=Seed(0xe658_58e6_3315_78ab);
    let keys=["","a","aa","a/b","a/ba","app.js","app.js.map","index.html","a\0","é","é/x","\u{10ffff}","b","bzz"];
    for i in 0..1_000_000 {
        let mut table=BTreeMap::new();
        for _ in 0..(i%9) { table.insert(*random.pick(&keys),()); }
        let mut query=*random.pick(&keys);
        if i%127==0 {
            table=BTreeMap::from([("app.js",()),("app.js.map",()),("index.html",())]);
            query="app.js";
        }
        let mut names=Vec::new();
        let mut ends=Vec::new();
        for key in table.keys() {
            names.extend(key.as_bytes());
            ends.push(names.len() as u32);
        }
        let want=table.keys().position(|k|*k==query).unwrap_or(table.len());
        let index=assets::del_asset_lookup(&names,&ends,query.as_bytes()).unwrap();
        assert_eq!(index as usize,want,"{i} {table:?} {query:?}");
        counts[11]+=1;
        accepted[10]+=(want<table.len()) as usize;

        let mut expected=BTreeSet::new();
        let mut packed=Vec::new();
        let mut state=[0;2];
        for _ in 0..=i%3 {
            let mut input=Vec::new();
            for _ in 0..random.next()%8 {
                let mut digest=[0;32];
                digest[31]=(random.next()%12) as u8;
                expected.insert(digest);
                input.extend(digest);
            }
            packed.resize(state[0] as usize*32+input.len(),0);
            assert_eq!(collection::del_union(&mut packed,&mut state,&input).unwrap(),1,"{i} {input:?}");
            assert_eq!(state,[expected.len() as u32,0],"{i} {expected:?}");
            assert!(expected.iter().map(|x|x.as_slice()).eq(packed.chunks_exact(32).take(expected.len())),"{i} {expected:?} {packed:?}");
        }
        let mut key=[0;32];
        key[31]=(random.next()%16) as u8;
        let name=stock::encode_hex(key);
        let missing=collection::del_unreferenced(name.as_bytes(),&mut packed,state[0]).unwrap();
        assert_eq!(missing,!expected.contains(&key),"{i} {name} {expected:?}");
        counts[12]+=1;
        accepted[11]+=missing as usize;
    }
}
