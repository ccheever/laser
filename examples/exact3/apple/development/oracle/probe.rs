use sha2::{Digest, Sha256};
use std::hint::black_box;
mod reference {
    include!(concat!(
        env!("RUST_TREE"),
        "/apple/development/src/selections.rs"
    ));
}
mod adapted {
    include!(concat!(env!("PORT"), "/oracle/adapter/selections.rs"));
}
include!(env!("BINDINGS"));

fn table(tag: u8, old: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut b = vec![88, 83, 84, tag];
    b.extend(Sha256::digest(old));
    b.extend(payload);
    b.extend(Sha256::digest(&b));
    b
}

fn compare(b: &[u8], old: &[u8], new: &[u8], extra: bool, save: bool) {
    let expected = reference::bind(b, old, new, extra).map(|(v, w)| (v, w.bytes, w.hashes));
    let actual = adapted::bind(b, old, new, extra).map(|(v, w)| (v, w.bytes, w.hashes));
    assert_eq!(
        expected, actual,
        "table={b:?} old={old:?} new={new:?} excess={extra}"
    );
    if save {
        let hex = |s: &[u8]| s.iter().map(|c| format!("\\x{c:02x}")).collect::<String>();
        let (v, n, h) = expected.unwrap_or_default();
        println!("dev_case(table: b\"{}\", old: b\"{}\", fresh: b\"{}\", extra: {extra}, want: b\"{}\", n: {n}, h: {h})",hex(b),hex(old),hex(new),hex(&v));
    }
}

fn time(which: u32, b: &[u8], old: &[u8], new: &[u8]) -> u128 {
    let start = std::time::Instant::now();
    for _ in 0..1000 {
        if which == 1 {
            black_box(adapted::bind(black_box(b), old, new, false).unwrap());
        } else {
            black_box(reference::bind(black_box(b), old, new, false).unwrap());
        }
    }
    start.elapsed().as_nanos()
}

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let old = [1; 256];
    let new = [2; 256];
    if mode=="wide" {
        let mut cases=0;
        for n in [0,1,55,56,63,64,65,65535,65536,65537,131071,131072,131073,16<<20] {
            let data=vec![0xab;n];
            for (prev,next,payload) in [(&data[..],&b"b"[..],&b""[..]),(b"a",&data[..],b""),(b"a",b"b",&data[..])] {
                let mut b=table(2,prev,payload);
                compare(&b,prev,next,true,false);
                b[4]^=1;
                compare(&b,prev,next,false,false);
                b[4]^=1;
                *b.last_mut().unwrap()^=1;
                compare(&b,prev,next,false,false);
                cases+=3;
            }
        }
        let data=vec![0;65537];
        compare(&data,b"",b"",false,false);
        println!("{}",cases+1);
        return
    }
    if mode == "control" {
        let big=vec![0;65537];
        compare(&table(1,&big,b"abc"),&big,b"new",false,false);
        compare(b"bad",b"",b"",false,false);
        assert_eq!(dev_slot(&mut [],0,true,0).unwrap(),-8);
        assert!(dev_rebuild(&[1],&mut [0;8]).unwrap());
        assert!(dev_order(&[1],&mut [0]).unwrap());
        assert_eq!(dev_tickets(&[42],&mut []).unwrap(),4);
        assert!(dev_batch(1,b"[]",b"[]",b"null",b"",0,0,0,&mut []).unwrap()>0);
        assert_eq!(dev_held(true,true,4).unwrap(),2);
        assert_eq!(dev_sequence(1,1,true,true,true,true).unwrap(),1);
        assert_eq!(dev_settle(false,false,true,false).unwrap(),3);
        assert!(dev_seed(true,b"app-calls-scan-history").unwrap());
        assert_eq!(dev_plan_status(true,true,37).unwrap(),37);
        assert_eq!(dev_flags(true,true).unwrap(),3);
        assert_eq!(dev_candidate(0,&[1;5],&[1;5]).unwrap(),2);
        assert_eq!(dev_missing(true,0).unwrap(),1);
        assert!(dev_role(b"x DIALOG",64).unwrap());
        assert_eq!(dev_disposition(false,true,false).unwrap(),2);
        assert_eq!(dev_submit(5,true).unwrap(),32);
        assert_eq!(dev_design(1,true,true,true).unwrap(),2);
        assert_eq!(dev_binding(true,69).unwrap(),4);
        compare(&table(1, b"x", b""), b"x", b"y", false, false);
        return;
    }
    if mode == "bench" {
        let b = table(2, &old, &[3; 256]);
        compare(&b, &old, &new, false, false);
        for i in 0..15 {
            let mut pair = [0; 3];
            for j in 0..3 {
                let k = (i + j) % 3;
                pair[k] = time(k as u32, &b, &old, &new);
            }
            println!("{} {} {}", pair[0], pair[1], pair[2]);
        }
    } else if mode == "vectors" {
        for tag in [0, 1, 2, 3] {
            let b = table(tag, b"a", b"");
            compare(&b, b"a", b"bc", false, true);
        }
        let b = table(2, b"a", b"xyz");
        for n in [0, 4, 67, 68, 70, 71] {
            compare(&b[..n], b"a", b"bc", true, true);
        }
        for i in [0, 1, 2, 4, 35, 36, 39, 70] {
            let mut v = b.clone();
            v[i] ^= 1;
            compare(&v, b"a", b"bc", false, true);
        }
    } else {
        let mut slots=Vec::new();
        let mut map=std::collections::BTreeMap::new();
        let mut keys=Vec::new();
        let mut seed = 17u64;
        let mut count = 0;
        for i in 0..1_000_000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key=(seed>>32)%16381;
            let insert=i%5!=0;
            let expected=map.get(&key).copied();
            loop {
                let hit=dev_slot(&mut slots,key,insert,keys.len() as u32).unwrap();
                if hit<0{
                    slots=vec![0;(-hit) as usize];
                    assert!(dev_rebuild(&keys,&mut slots).unwrap());
                    continue;
                }
                if insert && expected.is_none(){
                    assert_eq!(hit,keys.len() as i64+1);
                    map.insert(key,hit);
                    keys.push(key);
                }else{
                    assert_eq!(hit,expected.unwrap_or(0),"ticket {key}, step {i}");
                }
                break;
            }
            let data = seed.to_le_bytes();
            let mut b = table(1 + (i % 2) as u8, &data, &old[..(seed % 257) as usize]);
            let at = (seed as usize >> 8) % b.len();
            match i % 6 {
                0 => b.truncate(at),
                1 => b[3] = data[0],
                2 => b[at] ^= data[1],
                3 => b[4] ^= 1,
                _ => (),
            }
            compare(
                &b,
                &data,
                &new[..(seed % 257) as usize],
                seed & 2 != 0,
                false,
            );
            let mut arg=*b"app-calls-scan-history";
            if i%3!=0 {arg[i%22]=data[1];}
            let flag=i%2==0;
            let candidate=&arg[..if i%4==0 {i%23}else{22}];
            assert_eq!(dev_seed(flag,candidate).unwrap(),flag && candidate==b"app-calls-scan-history","{candidate:?}");
            let sep=char::from(data[0]);
            let text=format!("{sep}{}{}{}{}",if i%2==0 {"DIALOG"} else {"alertDialog"},sep,if i%3==0{" "}else{"a"},sep);
            for (role,id) in [("dialog",64),("alertdialog",128)] {
                let want=text.split_ascii_whitespace().any(|t|t.eq_ignore_ascii_case(role));
                assert_eq!(dev_role(text.as_bytes(),id).unwrap(),want,"{text:?}");
            }
            count += 1;
        }
        let mut order=vec![0;keys.len()];
        assert!(dev_order(&keys,&mut order).unwrap());
        assert!(order.iter().map(|&i|keys[i as usize]).eq(map.keys().copied()));
        println!("seed, ticket, bind and role inputs each {count}");
    }
}
