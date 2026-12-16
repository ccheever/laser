#[allow(dead_code)]
#[path = "abi/lists.rs"]
mod lists;
include!("needles.rs");

fn main() {
    let mut seed = 1245u32;
    let mut buf = [0u8; 256];
    let mut checked = [0u64; 6];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let ok = seed & 32 != 0;
        let kind = (seed >> 20) as usize % 8;
        let marker = markers()[kind];
        let token = match seed % 10 {
            0 => "Test Case",
            1 => "Executed ",
            2 => "test result: ok. 1 passed;",
            3 => "the edge fired",
            4 => "page 2 asked at",
            5 => "a wake armed after the search closed",
            6 => marker,
            7 => FORBIDDEN_P9_SYMBOLS[(seed >> 8) as usize % FORBIDDEN_P9_SYMBOLS.len()],
            8 => "ø🦊",
            _ => "",
        };
        let prefix = ["", "\n", "\r\n", "x", "⚡", "\0", "\r", "test result: "][(seed >> 8) as usize % 8];
        let suffix = ["", "\n", " suffix", "é", "\r\n", token][(seed >> 16) as usize % 6];
        let s = format!("{prefix}{token}{suffix}");
        let bytes = s.as_bytes();
        let scrolled = lists::at_lists_scroll(bytes).unwrap();
        assert_eq!(scrolled, scroll(&s), "{i} {s:?}");
        let child = lists::at_lists_child(ok,bytes).unwrap();
        assert_eq!(child,ok && s.lines().any(|l|l.starts_with("test result: ok. 1 passed;")), "{i} {s:?}");
        let symbol = lists::at_lists_symbol(bytes).unwrap();
        assert_eq!(symbol as usize,FORBIDDEN_P9_SYMBOLS.iter().position(|f|s.contains(f)).map_or(0,|n|n+1),"{i} {s:?}");
        let (out,err) = if seed & 4096 != 0 { (&s[..],"") } else { ("",&s[..]) };
        let probe = lists::at_lists_probe(kind as u32,ok,out.as_bytes(),err.as_bytes()).unwrap();
        assert_eq!(probe,if kind%4==0 {ok && out.contains(marker)} else {!ok && err.contains(marker)}, "{i} {s:?}");
        let index = (seed>>5) as usize % 5;
        let (_,expected) = seeds()[index];
        let armed = seed & 256 != 0;
        let stalled = seed & 2048 != 0;
        let wake = lists::at_lists_wake(index as u32, armed, stalled,bytes,&[0,bytes.len() as u32]).unwrap();
        assert_eq!(wake,!expected.is_empty() && s.starts_with(expected) && (index!=4 || (armed && !stalled)), "{i} {s:?}");
        let old = if token.is_empty() || seed & 0x10000 != 0 { "?" } else { token };
        let all = seed & 0x80000 != 0;
        let replacement = if all { s.replace(old, "a") } else { s.replacen(old, "a", 1) };
        let cap = if seed&64==0 { buf.len() } else { (seed>>18) as usize % 50 };
        buf.fill(91);
        let n = lists::at_lists_replace(bytes,old.as_bytes(),b"a",all,&mut buf[..cap]).unwrap();
        if !s.contains(old) { assert_eq!(n,-1,"{i} {s:?}"); }
        else if replacement.len()>cap {assert_eq!(n,-2-replacement.len() as i64,"{i} {s:?}");}
        else {
            assert_eq!(n as usize,replacement.len(),"{i} {s:?}");
            assert_eq!(&buf[..n as usize],replacement.as_bytes(),"{i} {s:?}");
        }
        assert!(buf[n.max(0) as usize..].iter().all(|b|*b==91),"{i} {s:?}");
        for n in &mut checked { *n+=1; }
    }
    println!("{checked:?}");
}
