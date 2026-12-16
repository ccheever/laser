// Differential grammar for the two JSON entry points and the public URL readers.
#![allow(unused_imports, dead_code)]
include!("reference.rs");
mod k {
    include!(concat!(env!("S"), "/native/route.rs"));
}
const SEED: u64 = 0xd3a1038;
struct Random(u64);
impl Random {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.0 >> 32) as usize % n
    }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.next(xs.len())]
    }
    fn path(&mut self) -> String {
        let mut s = self
            .pick(&["", "/", "//", "/x/../", "https://x/", "ex:", "./", "/a/"])
            .to_owned();
        for _ in 0..self.next(7) {
            s.push_str(self.pick(&[
                "", "a", "b", "~", "/", "..", ".", "../", "%2e", "%2F", "%", "%ff", "%00",
                "%C3%A9", ":id", "😀", "é", "中", "\0", "\t", "\r\n", " ", "?", "&", "=", "+", "#",
                "\\", "\"",
            ]));
        }
        s.push_str(self.pick(&[
            "", "", "", "/", "?x=+&x=b", "?x=%20#x", "#", "#a%2f", "?", "?a&b=x",
        ]));
        s
    }
}
struct Machine {
    h: Vec<u32>,
    out: Vec<u8>,
    saved: Vec<u32>,
}
impl Machine {
    fn compare(&mut self, i: usize, src: &[u8], expected: Option<V>, again: bool) {
        let result = if again {
            self.h[..self.saved.len()].copy_from_slice(&self.saved);
            k::route_again(src, &mut self.out, &mut self.h)
        } else {
            k::route_run(src, &mut self.out, &mut self.h)
        };
        let n = result.unwrap_or_else(|e| panic!("seed={SEED} i={i} {src:?}: {e:?}")) as usize;
        let actual = (n != 0).then(|| serde_json::from_slice::<V>(&self.out[..n]).unwrap());
        assert_eq!(
            actual,
            expected,
            "seed={SEED} i={i} again={again} input={:?} bytes={src:?}",
            String::from_utf8_lossy(src)
        );
    }
    fn request(&mut self, i: usize, q: &V) {
        self.compare(
            i,
            &serde_json::to_vec(q).unwrap(),
            Some(reference(q)),
            false,
        );
    }
}
fn main() {
    let n = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut rnd = Random(SEED);
    let mut m = Machine {
        h: vec![0; 1 << 22],
        out: vec![0; 1 << 20],
        saved: vec![],
    };
    let home = json!({"name":"home","pattern":"/","tab":true,"notfound":false,"parent":null});
    let mut table = json!({"routes":[home,{"name":"r","pattern":"/a","tab":false,"notfound":false,"parent":0}]});
    let published: Table = serde_json::from_value(table.clone()).unwrap();
    let index = published.pattern_index(|| {});
    m.request(
        0,
        &json!({"op":"publish","table":table,"pattern_index":true}),
    );
    m.saved = m.h[..m.h[4] as usize].to_vec();
    let mut refused = 0;
    for i in 0..n {
        let a = if i == 0 {
            "x".repeat(16384)
        } else {
            rnd.path()
        };
        for op in [
            "canonical",
            "component",
            "location",
            "fragment",
            "fragment_id",
            "segment",
            "search",
            "protocol",
        ] {
            let mut q = json!({"op":op,"arg":a});
            if op == "protocol" || op == "search" {
                q["name"] = json!(rnd.pick(&["x", "a", "", "ex", "https", "é"]));
            }
            if op == "protocol" {
                q["template"] = json!(rnd.pick(&["/%s", "%s", "/a?x=%s", "%s%s", ""]));
            }
            m.request(i, &q);
        }
        table["routes"][1]["pattern"] = json!(if i % 3 == 0 {
            rnd.path()
        } else {
            rnd.pick(&[
                "/x/../a",
                "//../~",
                "//../a",
                "/a",
                "/:id",
                "/:",
                "/a/:id",
                "/a/:id/:id",
                "/a//b",
                "/é",
                "/",
                "",
            ])
            .into()
        });
        table["routes"][1]["notfound"] = json!(rnd.next(9) == 0);
        for op in ["check", "lookup", "match", "pattern", "chain"] {
            m.request(i, &json!({"op":op,"arg":a,"table":table}));
        }
        // Also exercise both decoders with the same escaped, damaged or deep
        // envelope. The unused field stays in the unsigned JSON wire subset.
        let mut q = json!({"op":"lookup","arg":a});
        let expected = json!(index.lookup(&a, || {}));
        q["table"] = serde_json::to_value(&published).unwrap();
        let mut src = serde_json::to_vec(&q).unwrap();
        src.pop();
        src.extend_from_slice(b",\n\"extra\":");
        let b = (i / 8) as u8;
        match i % 8 {
            0 => src.extend_from_slice(&[b'"', b, b'"']),
            1 => src.extend_from_slice(&[b'"', b'\\', b, b'"']),
            2 => src.extend_from_slice(format!("\"\\u{:04x}\"", rnd.next(65536)).as_bytes()),
            3 => {
                let d = [0, 1, 2, 125, 126, 127, 128][rnd.next(7)];
                src.extend(vec![b'['; d]);
                src.extend(vec![b']'; d]);
            }
            4 => src.extend_from_slice(
                rnd.pick(&[
                    "null",
                    "false",
                    "true",
                    "0",
                    "18446744073709551615",
                    "[1,]",
                    "{}",
                    "[{},[true,null]]",
                    "{\"x\":1,}",
                ])
                .as_bytes(),
            ),
            5 => src.extend_from_slice(&[b'"', 0xf0, b, 0x98, 0x80, b'"']),
            6 => src.extend_from_slice(&[b'[', b, b']']),
            _ => src.extend_from_slice(serde_json::to_string(&rnd.path()).unwrap().as_bytes()),
        }
        src.push(b'}');
        let ok = serde_json::from_slice::<V>(&src).is_ok();
        refused += usize::from(!ok);
        m.compare(i, &src, ok.then(|| expected.clone()), false);
        m.compare(i, &src, ok.then_some(expected), true);
    }
    println!("{n} grammar cases per entry, {refused} envelope refusals, seed {SEED}");
}
