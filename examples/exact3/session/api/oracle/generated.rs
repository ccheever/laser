// Link the unmodified Rust package and the native K ABI into one process.
use exact_session_api::*;
use serde_json::{Value, from_slice, to_vec};
mod k {
    include!(concat!(env!("K_ABI"), "/port.rs"));
}

fn document(i: usize, n: u64) -> Vec<u8> {
    let b = (n >> 32) as u8;
    let leaf = match i % 11 {
        0 => "true".into(),
        1 => "null".into(),
        2 => r#""""#.into(),
        3 => r#""\uD83C\uDF3F\n\u0000""#.into(),
        4 => format!(r#""\u{:04x}""#, n & 65535),
        5 => format!("-{}.25e{}", n % 999, n % 350),
        6 => format!(r#""{n}/α""#),
        _ => n.to_string(),
    };
    let depth = match i % 61 {
        0 => 127,
        1 => 128,
        _ => (n >> 61) as usize,
    };
    let mut s = match i % 10 {
        0 => Vec::new(),
        1 => vec![b],
        2 => format!(r#"{{"a":0,"z":1,"\u0061":{leaf}}}"#).into_bytes(),
        3 => format!("{leaf}\ntrue").into_bytes(),
        4 => format!("[{leaf},null,true,{{\"x\":{leaf}}}]").into_bytes(),
        5 => vec![34, b, 34],
        6 => format!(" {}{}{}\t", "[".repeat(depth), leaf, "]".repeat(depth)).into_bytes(),
        _ => leaf.into_bytes(),
    };
    if !s.is_empty() {
        let j = n as usize % s.len();
        match i % 17 {
            0 => s.truncate(j),
            1 => s.insert(j, b),
            2 => s[j] = b,
            _ => {}
        }
    }
    s
}

fn main() {
    let mut seed = 0x5eed123456789abcu64;
    let (mut count, mut accepted, mut parsed) = (0, 0, 0);
    let mut tape = [0; 4096];
    let mut dst = [0; 4096];
    let mut row = [0; 4096];
    let mut nodes = [0; 256];
    let mut text = [0; 1024];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let b = (seed >> 32) as u8;
        let id = match i % 9 {
            0 => format!("+{seed}.+{seed:020X}"),
            1 => format!("0{seed}.{:x}", seed as u128 + u64::MAX as u128),
            2 => format!("{seed}0.{seed:x}"),
            3 => format!("{seed}.{}", char::from(b)),
            4 => format!(".{seed}.0"),
            5 => format!("{}.{seed:x}", char::from(b)),
            _ => checkpoint(seed, seed.rotate_left(13)),
        };
        let mut pair = [0; 2];
        let ok = k::sa_parse(id.as_bytes(), &mut pair).unwrap();
        assert_eq!(
            ok.then_some((pair[0], pair[1])),
            parse_checkpoint(&id),
            "case {i} {id:?}"
        );
        parsed += usize::from(ok);
        let s = document(i, seed);
        let mut rest = &s[..];
        let answer = receive::<Value>(&mut rest);
        let line = &s[..s.len() - rest.len()];
        assert_eq!(
            k::sa_next(0, &s).unwrap(),
            line.len() as i64,
            "case {i} {s:?}"
        );
        let fill = k::sa_fill(0, 0, &s, &mut dst).unwrap();
        assert_eq!(fill & 0xffffffff, line.len() as u64, "case {i} {s:?}");
        assert_eq!(&dst[..line.len()], line, "case {i} {s:?}");
        let status = match &answer {
            Ok(Some(_)) => 1,
            Ok(None) => 0,
            Err(_) => -2,
        };
        assert_eq!(k::sa_receive(line).unwrap(), status, "case {i} {s:?}");
        let len = k::sa_encode(6, line, &mut tape, &mut nodes, &mut text, &mut dst).unwrap();
        if let Ok(Some(value)) = answer {
            accepted += 1;
            let bytes = to_vec(&value).unwrap();
            assert!(len >= 0, "case {i} {s:?} {len}");
            assert_eq!(&dst[..len as usize], bytes, "case {i} {s:?}");
        } else {
            assert_eq!(len, -2, "case {i} {s:?}");
        }

        let name = match i % 5 {
            0 => String::new(),
            1 => format!("a\n{seed}\t\"\\🍀"),
            _ => format!("{}-{seed}", char::from(b)),
        };
        let input = match i % 7 {
            0 => Input::Open { url: name.clone() },
            1 => Input::Press {
                target: name.clone(),
            },
            2 => Input::Edit {
                token: name.clone(),
            },
            3 => Input::Back,
            4 => Input::Deliver {
                ticket: seed,
                reply: name.clone(),
            },
            5 => Input::Type {
                target: name.clone(),
                text: id.clone(),
            },
            _ => Input::Other { kind: name.clone() },
        };
        let turn = Recorded {
            turn: seed,
            checkpoint: id,
            input,
            arrival: None,
            handler: Handler::Router,
            writes: vec![],
            issued: vec![],
            cancelled: vec![],
            completed: None,
            commit: Commit::Accepted,
            url: name.clone(),
            revisions: Revisions::default(),
            mounted: vec![],
            unmounted: vec![],
        };
        let src = to_vec(&turn).unwrap();
        let n = k::sa_cite(&src, &mut dst).unwrap();
        assert!(n >= 0, "case {i} {turn:?}");
        assert_eq!(
            &dst[..n as usize],
            to_vec(&Cited::of(&turn)).unwrap(),
            "case {i} {turn:?}"
        );
        let n = k::sa_render(4, &src, &mut row, &mut dst).unwrap();
        assert!(n >= 0, "case {i} {turn:?}");
        assert_eq!(
            &dst[..n as usize],
            turn.to_string().as_bytes(),
            "case {i} {turn:?}"
        );
        let mut wire = Vec::new();
        send(&mut wire, &turn).unwrap();
        let n = k::sa_send(&src, &mut dst).unwrap();
        assert!(n >= 0, "case {i} {turn:?}");
        assert_eq!(&dst[..n as usize], wire, "case {i} {turn:?}");
        let mut v = format!(
            r#"{{"text":{},"result":[{seed},{{"b":null,"a":true}}],"findings":[]}}"#,
            serde_json::to_string(&name).unwrap()
        )
        .into_bytes();
        match i % 13 {
            0 => v.insert(seed as usize % v.len(), b),
            1 => v.truncate(seed as usize % v.len()),
            2 => v[8] = b,
            _ => {}
        }
        let expected = from_slice::<OpenVerdict>(&v).map(|x| to_vec(&x).unwrap());
        let n = k::sa_encode(41, &v, &mut tape, &mut nodes, &mut text, &mut dst).unwrap();
        match expected {
            Ok(bytes) => {
                assert!(n >= 0, "case {i} {v:?}");
                assert_eq!(&dst[..n as usize], bytes, "case {i} {v:?}");
            }
            Err(_) => assert_eq!(n, -2, "case {i} {v:?}"),
        }
        count += 1;
    }
    println!("cases={count} accepted={accepted} parsed={parsed}");
}
