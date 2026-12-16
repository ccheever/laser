include!(concat!(env!("K_ABI"), "/op.rs"));
include!(concat!(
    env!("EXACT3_DIR"),
    "/engine/wire/oracle/measure.rs"
));
use exact_op::*;
use serde_json::to_string as encode;
#[allow(dead_code)]
mod reference {
    include!(concat!(env!("EXACT3_DIR"), "/cli/op/oracle/vectors.rs"));
    use exact_diag::{ids, Fix};
    fn harvest() {}
    fn finding(severity: Severity) -> Diagnostic {
        let mut d = Diagnostic::new(ids::CLI_UNKNOWN_VERB, "x");
        d.class = Class::Finding;
        d.severity = severity;
        d
    }
    pub fn fixture(seed: u64) -> (Outcome, Receipt) {
        sample(seed)
    }
    pub fn args(seed: u64) -> (Request, String) {
        let r = request(seed as i64);
        let s = pack(&r);
        (r, s)
    }
}
fn k(mode: u32, strict: bool, s: &str, key: &str) -> String {
    let mut dst = vec![0; 8 * s.len() + 256];
    let n = ffi::op_run(
        mode,
        strict,
        s.as_bytes(),
        key.as_bytes(),
        &mut vec![0; s.len()],
        &mut vec![0; 4 * s.len() + 4],
        &mut vec![0; s.len() + 4],
        &mut dst,
    )
    .unwrap() as usize;
    assert!(n > 0 && n <= dst.len(), "{mode} {n} {s}");
    dst.truncate(n);
    String::from_utf8(dst).unwrap()
}
fn main() {
    let s = encode(&reference::fixture(173).0.findings).unwrap();
    if measure(|laser| {
        let mut sum = 0;
        for i in 0..1000 {
            let bytes = black_box(&s);
            let strict = i % 2 == 0;
            let answer = if laser {
                k(8, strict, bytes, "")
            } else {
                let d: Vec<exact_diag::Diagnostic> = serde_json::from_str(bytes).unwrap();
                let v = Verdict::of(&d, strict);
                encode(&(v.word(), v.exit_code())).unwrap()
            };
            sum += black_box(answer).bytes().map(u64::from).sum::<u64>();
        }
        sum
    }) {
        return;
    }
    let mut seed = 717u64;
    let mut count = 0;
    for i in 0..1000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let (mut o, r) = reference::fixture(seed);
        let strict = seed >> 63 != 0;
        if i % 3 == 0 {
            o.next.clear()
        }
        if i % 5 == 0 {
            o.findings.push(o.findings[0].clone())
        }
        if i % 7 == 0 {
            o.findings[0].consequences.reverse()
        }
        if i % 11 == 0 {
            o.findings.clear()
        }
        let verb = (i % 2 == 0).then_some("go\n\"é\\");
        let s = encode(&(
            verb,
            &o.result,
            &o.text,
            &o.findings,
            &o.next,
            &o.artifacts,
            &r,
        ))
        .unwrap();
        let e = Envelope::new(verb, o, r, strict);
        assert_eq!(k(0, strict, &s, ""), encode(&e).unwrap());
        assert_eq!(k(7, strict, &s, ""), encode(&e.text).unwrap());
        let (req, s) = reference::args(seed);
        assert_eq!(k(1, false, &s, ""), encode(&req.input()).unwrap());
        assert_eq!(k(6, false, &s, "x"), encode(&req.integer("x")).unwrap());
        count += 4;
        let raw = seed.to_le_bytes();
        let mut out = [0; 32];
        let n = ffi::op_path(b"/a", &raw, true, &mut out).unwrap();
        assert_eq!(&out[..n as usize], String::from_utf8_lossy(&raw).as_bytes());
        let n = ffi::op_path(b"/a", &raw, false, &mut out).unwrap();
        let os: &std::ffi::OsStr = std::os::unix::ffi::OsStrExt::from_bytes(&raw);
        assert_eq!(
            &out[..n as usize],
            std::path::Path::new("/a")
                .join(os)
                .as_os_str()
                .as_encoded_bytes()
        );
        count += 2;
    }
    let mut rows = 0;
    for i in 0..1_000_000u32 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let raw = seed.to_be_bytes();
        let b = ffi::OpBinding {
            lo: 0,
            hi: 1,
            tag: 2,
            start: 1,
            end: 9,
            number: 0,
        };
        let mut data = [0; 9];
        data[0] = b'f';
        data[1..].copy_from_slice(&raw);
        let mut buf = [0; 32];
        let r = ffi::op_select(5, b"go", b"f", b"/a", &data, &[b], &mut buf).unwrap();
        let os: &std::ffi::OsStr = std::os::unix::ffi::OsStrExt::from_bytes(&raw);
        assert_eq!(r.error, 0, "input {i}: {raw:?}");
        assert_eq!(
            &buf[..r.size as usize],
            std::path::Path::new("/a")
                .join(os)
                .as_os_str()
                .as_encoded_bytes(),
            "input {i}: {raw:?}"
        );
        let n = ffi::op_path(b"", &raw, true, &mut buf).unwrap();
        assert_eq!(
            &buf[..n as usize],
            String::from_utf8_lossy(&raw).as_bytes(),
            "input {i}: {raw:?}"
        );
        rows += 1;
    }
    println!("{rows} typed path selections and lossy displays matched");
    println!("{count} seeded envelope, text, request, integer and OS path results matched");
}
