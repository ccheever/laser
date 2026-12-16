// Seeded generated inputs for all byte-consuming entries. Use separate
// invalid-octet cases for the K boundary, since Rust takes validated str.
use ses_bindings::{ses_host_design, ses_host_undo, ses_host_expect};

fn next(s: &mut u64) -> usize {
    *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*s >> 32) as usize
}

fn main() {
    let file="aé\n";
    let digest=plan_digest(file.as_bytes());
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for cut in [2..3,1..2] {
        let rust=std::panic::catch_unwind(||changed_lines(file,cut.clone(),""));
        assert!(rust.is_err());
        for read in [parts::direct,parts::inverse] {
            let k=std::panic::catch_unwind(||read(file.as_bytes(),&digest,"",cut.start,cut.end));
            assert_eq!(k.is_err(),rust.is_err());
            assert_eq!(read(file.as_bytes(),"","",cut.start,cut.end),None);
        }
    }
    std::panic::set_hook(hook);
    let mut seed = 0x51cad42;
    let mut count = 0;
    let mut invalid = 0;
    let parts = ["", "a", "we", "web", "web#", "#", "#99", "0", "\0", "\r\n", "α", "é", "ê", "𐀀", "😀", "\u{10ffff}"];
    let rounds=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    for _ in 0..rounds {
        let mut pick = || parts[next(&mut seed) % parts.len()];
        let prefix = pick();
        let suffix = pick();
        let mut a = [prefix,pick(),suffix].concat();
        if count % 3 == 0 { a.push(char::from(count as u8)); }
        if count % 1024 == 0 { a.push_str(&"x".repeat(55 + count/1024 % 74)); }
        let b = [prefix,pick(),suffix].concat();
        let cut = splice_range(&a,&b);
        assert_eq!(ses_host_design(a.as_bytes(),b.as_bytes()).unwrap(),
            ((cut.start as u64) << 32) | cut.end as u64, "{a:?} {b:?}");
        let old = &a[cut.clone()];
        let stop = b.len()-(a.len()-cut.end);
        let written = &b[cut.start..stop];
        let digest = plan_digest(b.as_bytes());
        let mut hash = [0;64];
        let mut was = vec![0;old.len()];
        let mut replacement = vec![0;written.len()];
        let n=ses_bindings::ses_host_splice(a.as_bytes(),b.as_bytes(),old.as_bytes(),count%2==0,
            cut.start as u32,cut.end as u32,&mut hash,&mut was,&mut replacement).unwrap();
        assert_eq!(n,(64+old.len()+written.len()) as i64,"{a:?} {b:?}");
        assert_eq!((&hash[..],&was[..],&replacement[..]),
            (digest.as_bytes(),old.as_bytes(),written.as_bytes()),"{a:?} {b:?}");
        let expected=changed_lines(&b,cut.start..stop,old).into_iter()
            .map(|line|line+"\n").collect::<String>();
        let mut restored=vec![0;a.len()];
        let mut diff=vec![0;expected.len()];
        let n=ses_bindings::ses_host_inverse(b.as_bytes(),&hash,&was,cut.start as u32,
            written.len() as u32,&mut restored,&mut diff).unwrap();
        assert_eq!(n,expected.len() as i64,"{a:?} {b:?}");
        assert_eq!((&restored[..],&diff[..]),(a.as_bytes(),expected.as_bytes()),"{a:?} {b:?}");
        assert_eq!(parts::design(&a,&b),(cut.start,cut.end),"{a:?} {b:?}");
        let image=parts::image(&a,&b,cut.start,cut.end,(count%2==0).then_some(old));
        assert_eq!((image.0.as_str(),image.1.as_str(),&image.2),(old,written,&digest),"{a:?} {b:?}");
        let paged=parts::inverse(b.as_bytes(),&digest,old,cut.start,stop).unwrap();
        assert_eq!((&paged.0[..],&paged.1[..]),(a.as_bytes(),expected.as_bytes()),"{a:?} {b:?}");
        hash[count%64]^=1;
        assert_eq!(ses_bindings::ses_host_inverse(b.as_bytes(),&hash,&was,cut.start as u32,
            written.len() as u32,&mut restored,&mut diff).unwrap(),-2,"{a:?} {b:?}");
        let mask = next(&mut seed);
        let held = mask & 1 != 0;
        let place = mask & 2 != 0;
        let app = mask & 4 != 0;
        let want=reference::route(&a,held,place,app);
        assert_eq!(ses_host_undo(a.as_bytes(),held,place,app).unwrap(),want,"{a:?}");
        let want=reference::expect(held,place.then_some(&a),&b);
        assert_eq!(ses_host_expect(held,place,a.as_bytes(),b.as_bytes()).unwrap(),want);
        assert_eq!(parts::expect(held,place.then_some(&a),&b),want,"{a:?} {b:?}");
        let permit = mask as u8;
        let expected=reference::revision(&a,&b,permit);
        assert_eq!(ses_bindings::ses_host_revision(a.as_bytes(),b.as_bytes(),permit).unwrap(),
            expected,"revision {a:?} {b:?} permit={permit}");
        let (x,y)=parts::comparison(a.as_bytes(),b.as_bytes());
        assert_eq!(ses_bindings::ses_host_revision(x,y,permit).unwrap(),expected,"{a:?} {b:?}");
        let verb = (mask % 8) as u32+1;
        let start=seed.min(u64::MAX-seed);
        let end=seed.max(u64::MAX-seed);
        let suffix=if mask & 256 != 0 { Some(suffix) } else { None };
        let expected=reference::message(verb,&a,&b,suffix,start as usize,end as usize);
        let mut bytes=vec![0;expected.len()];
        let n=ses_bindings::ses_host_refusal(verb,a.as_bytes(),b.as_bytes(),
            suffix.unwrap_or_default().as_bytes(),start,end,suffix.is_some(),&mut bytes).unwrap();
        assert_eq!(n,expected.len() as i64,"{verb} {expected:?}");
        assert_eq!(bytes,expected.as_bytes(),"{verb} {expected:?}");
        assert_eq!(parts::message(verb,&a,&b,suffix,start,end),expected,"{verb} {a:?} {b:?}");
        let mut raw = a.into_bytes();
        raw.push(count as u8);
        if std::str::from_utf8(&raw).is_err() {
            assert_eq!(ses_host_undo(&raw,held,place,app).unwrap(),0);
            assert_eq!(ses_host_design(&raw,b.as_bytes()).unwrap(),u64::MAX);
            assert_eq!(ses_bindings::ses_host_splice(&raw,b.as_bytes(),&[],false,0,raw.len() as u32,
                &mut hash,&mut was,&mut replacement).unwrap(),-2,"{raw:?}");
            let sha=plan_digest(&raw);
            assert_eq!(ses_bindings::ses_host_inverse(&raw,sha.as_bytes(),&[],0,0,
                &mut restored,&mut diff).unwrap(),-1,"{raw:?}");
            invalid += 1;
        }
        count += 1;
    }
    println!("{count} {invalid}");
}
