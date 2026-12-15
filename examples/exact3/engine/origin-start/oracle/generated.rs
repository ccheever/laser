// Only this differential target links the original source beside the adapter.
#[allow(dead_code, unused_imports)]
#[path = "data/reference/lib.rs"]
mod reference;
use exact_origin_start as port;
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};

struct Generator(u64);
impl Generator {
    fn byte(&mut self) -> u8 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.0.to_be_bytes()[0]
    }
    fn text(&mut self) -> String {
        let mut s = String::new();
        for _ in 0..self.byte() % 16 {
            let c = match self.byte() % 6 {
                0 => '\n',
                1 => '`',
                2 => '📦',
                3 => '界',
                _ => char::from(self.byte()),
            };
            s.push(c);
        }
        s
    }
}
#[test]
fn generated() {
    let seed = 0x714ee7b21;
    let mut g = Generator(seed);
    let mut counts = [0usize; 3];
    let mut messages = 0;
    for i in 0..1_000_000 {
        let mut bytes = vec![b'/'; usize::from(g.byte() % 48) + 1];
        for b in &mut bytes[1..] {
            *b = g.byte();
        }
        match i % 11 {
            0 => bytes.clear(),
            1 => bytes[0] = b'.',
            2 => bytes.extend_from_slice(b"//"),
            3 => bytes.extend_from_slice(b"/."),
            4 => bytes.push(0xff),
            _ => {}
        }
        let base = Path::new(OsStr::from_bytes(&bytes));
        let mut key: String = (0..64)
            .map(|_| char::from(b"0123456789abcdef"[usize::from(g.byte() % 16)]))
            .collect();
        let pos = usize::from(g.byte() % 64);
        match i % 10 {
            0 => key.clear(),
            1 => key.truncate(63),
            2 => key.push('a'),
            3 => key.replace_range(pos..pos + 1, &char::from(g.byte() % 128).to_string()),
            4 => key.replace_range(0..4, "📦"),
            5 => key.replace_range(pos..pos + 1, "G"),
            6 => key.replace_range(0..2, "é"),
            _ => {}
        }
        let expected = reference::account_directory(base, &key);
        let actual = port::account_directory(base, &key);
        let wrapped = port::AccountDirectory::new(base, &key).map(|d| d.path().to_owned());
        for result in [&actual, &wrapped] {
            match (&expected, result) {
                (Ok(a), Ok(b)) if a.as_os_str() == b.as_os_str() => {}
                (Err(a), Err(b))
                    if a.name == b.name
                        && a.path.as_os_str() == b.path.as_os_str()
                        && matches!(
                            (&a.why, &b.why),
                            (reference::Why::Relative, port::Why::Relative)
                                | (reference::Why::AccountKey, port::Why::AccountKey)
                        ) => {}
                _ => panic!("input {i} base={bytes:?} key={key:?}: {expected:?} vs {result:?}"),
            }
        }
        counts[match expected {
            Ok(_) => 0,
            Err(e) if e.why == reference::Why::Relative => 1,
            _ => 2,
        }] += 1;
        let (name, detail, app) = (g.text(), g.text(), g.text());
        macro_rules! refusal {
            ($m:ident) => {
                $m::StartRefused {
                    name: name.clone(),
                    path: base.into(),
                    why: match i % 6 {
                        0 => $m::Why::Envelope(detail.clone()),
                        1 => $m::Why::AccountSource(detail.clone()),
                        2 => $m::Why::Engine(detail.clone()),
                        3 => $m::Why::Catalog(detail.clone()),
                        4 => $m::Why::Silent,
                        _ => $m::Why::OtherApp {
                            name: detail.clone().into(),
                            app: app.clone().into(),
                        },
                    },
                }
            };
        }
        let (r, k) = (refusal!(reference), refusal!(port));
        assert_eq!(r.message(), k.message(), "input {i} {r:?}");
        assert_eq!(
            r.retry() == reference::Retry::Later,
            k.retry() == port::Retry::Later,
            "input {i} {r:?}"
        );
        messages += 1;
    }
    assert!(counts.iter().all(|&n| n > 0));
    println!(
        "generated {seed} {} {} {} {messages}",
        counts[0], counts[1], counts[2]
    );
}
