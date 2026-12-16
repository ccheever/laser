// Seeded generated inputs for both variable-text decisions. Use separate
// invalid-octet cases for the K boundary, since Rust takes validated str.
use ses_bindings::{ses_host_design, ses_host_undo, ses_host_expect};

fn next(s: &mut u64) -> usize {
    *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*s >> 32) as usize
}

fn main() {
    let mut seed = 0x51cad42;
    let mut count = 0;
    let mut invalid = 0;
    let parts = ["", "a", "we", "web", "web#", "#", "#99", "0", "\0", "\r\n", "α", "é", "ê", "𐀀", "😀", "\u{10ffff}"];
    let rounds=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    for _ in 0..rounds {
        let mut pick = || parts[next(&mut seed) % parts.len()];
        let prefix = pick();
        let suffix = pick();
        let a = [prefix,pick(),suffix].concat();
        let b = [prefix,pick(),suffix].concat();
        let cut = splice_range(&a,&b);
        assert_eq!(ses_host_design(a.as_bytes(),b.as_bytes()).unwrap(),
            ((cut.start as u64) << 32) | cut.end as u64, "{a:?} {b:?}");
        let mask = next(&mut seed);
        let held = mask & 1 != 0;
        let place = mask & 2 != 0;
        let app = mask & 4 != 0;
        let want = if a.split('#').next() != Some("web") { 1 }
            else if !held { 2 } else if !place { 1 } else if !app { 3 } else { 4 };
        assert_eq!(ses_host_undo(a.as_bytes(),held,place,app).unwrap(),want,"{a:?}");
        let want = if !held { 1 } else if place && a!=b { 2 } else { 0 };
        assert_eq!(ses_host_expect(held,place,a.as_bytes(),b.as_bytes()).unwrap(),want);
        let permit = mask as u8;
        let expected = if a != b { 1 } else if permit == 1 { 2 } else { 0 };
        assert_eq!(ses_bindings::ses_host_revision(a.as_bytes(),b.as_bytes(),permit).unwrap(),
            expected,"revision {a:?} {b:?} permit={permit}");
        let verb = (mask % 8) as u32+1;
        let start=seed;
        let end=u64::MAX-seed;
        let suffix=if mask & 256 != 0 { Some(suffix) } else { None };
        let expected=match verb {
            1 => format!("This session has no accepted source edit to undo on `{a}`."),
            2 => format!("The last edit cannot be taken back on `{a}` because its design file is outside the app's named sources. Revert that edit in source."),
            3 => format!("The next edit is {a} at {b}:{start}..{end}. Retry with that edit id."),
            4 => format!("{a} changed after {b}; re-read or revert it before undoing.{}",suffix.map_or(String::new(),|s|format!(" {s}"))),
            5 => format!("The host answered `{a}` with {b}"),
            6 => format!("`{a}` cannot stage a style edit by selection; give a test id"),
            7 => format!("the style edit requires rollback through the accepted checkpoint: {a}"),
            _ => format!("{a}{}",suffix.map_or(String::new(),|s|format!("; reopen the accepted checkpoint: {s}"))),
        };
        let mut bytes=vec![0;expected.len()];
        let n=ses_bindings::ses_host_refusal(verb,a.as_bytes(),b.as_bytes(),
            suffix.unwrap_or_default().as_bytes(),start,end,suffix.is_some(),&mut bytes).unwrap();
        assert_eq!(n,expected.len() as i64,"{verb} {expected:?}");
        assert_eq!(bytes,expected.as_bytes(),"{verb} {expected:?}");
        let mut raw = a.into_bytes();
        raw.push((mask >> 8) as u8);
        if std::str::from_utf8(&raw).is_err() {
            assert_eq!(ses_host_undo(&raw,held,place,app).unwrap(),0);
            assert_eq!(ses_host_design(&raw,b.as_bytes()).unwrap(),u64::MAX);
            invalid += 1;
        }
        count += 1;
    }
    println!("{count} {invalid}");
}
