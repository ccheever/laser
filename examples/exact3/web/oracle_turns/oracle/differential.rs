//! Differential check of oracle_turns/support.lsrk against the unmodified
//! Rust it ports: web/tests/support/script_bytes.rs and collections.rs are
//! included verbatim from the pinned tree (check.py fills in the paths).
//! Exits 1 at the first disagreement and prints the case.
#[path = "@RUST@/web/tests/support/script_bytes.rs"]
mod script_bytes;
#[path = "@RUST@/web/tests/support/collections.rs"]
mod collections;
#[allow(dead_code, non_camel_case_types, unused_imports, clippy::all)]
mod k {
    include!("@ABI@/support.rs");
}

use std::path::Path;

/// A deterministic generator, so a failure reproduces.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn fail(what: &str, case: &str, rust: &str, k: &str) -> ! {
    eprintln!("MISMATCH {what}\n case: {case}\n rust: {rust}\n k:    {k}");
    std::process::exit(1)
}

/// script_bytes.rs's encoder, applied to K's bodies.
fn brotli(body: &[u8]) -> u64 {
    let encoder = brotlic::BrotliEncoderOptions::new()
        .quality(brotlic::Quality::best())
        .window_size(brotlic::WindowSize::new(22).unwrap())
        .build()
        .unwrap();
    std::io::copy(&mut brotlic::CompressorReader::with_encoder(encoder, body), &mut std::io::sink()).unwrap()
}

fn k_scripts(html: &[u8]) -> Result<Vec<(u32, u32)>, i64> {
    let mut dst = vec![0u32; 2 * (html.len() / 8 + 2)];
    let n = k::web_turns_scripts(html, &mut dst).expect("K call");
    if n < 0 {
        return Err(n);
    }
    Ok((0..n as usize).map(|i| (dst[2 * i], dst[2 * i + 1])).collect())
}

fn scripts(docs: &[Vec<u8>], dir: &Path) -> (usize, usize) {
    let mut panics = 0;
    for (i, html) in docs.iter().enumerate() {
        let path = dir.join(format!("doc{i}.html"));
        std::fs::write(&path, html).unwrap();
        let rust = std::panic::catch_unwind(|| script_bytes::inline_script_sizes(&path));
        let case = String::from_utf8_lossy(html).into_owned();
        match (rust, k_scripts(html)) {
            (Err(_), Err(-2)) => panics += 1,
            (Ok(sizes), Ok(spans)) => {
                let ksizes: Vec<u64> =
                    spans.iter().map(|&(s, l)| brotli(&html[s as usize..(s + l) as usize])).collect();
                if sizes != ksizes {
                    fail("scripts", &case, &format!("{sizes:?}"), &format!("{ksizes:?} {spans:?}"));
                }
            }
            (r, kk) => fail("scripts", &case, &format!("{:?}", r.map_err(|_| "panic")), &format!("{kk:?}")),
        }
        std::fs::remove_file(&path).unwrap();
    }
    (docs.len(), panics)
}

fn script_docs(rust: &Path) -> Vec<Vec<u8>> {
    let mut docs: Vec<Vec<u8>> = [
        "", "<p>none</p>", "<script>a</script>", "<script></script>", "<script", "<script>",
        "<script>abc", "<script a='>'>x</script>", "<scriptx>y</script><script>",
        "<script>a<script>b</script>", "x<script>1</script>y<script type=m>22</script>z",
        "<script>é</script>", "<SCRIPT>no</SCRIPT>", "</script><script>q</script>",
        "<script>a</script></script>", "<script\n>\n</script>",
    ]
    .iter()
    .map(|s| s.as_bytes().to_vec())
    .collect();
    for name in ["web/tests/two-copies.html", "web/tests/mode-boundaries.html",
                 "web/tests/shadow-before/dead-shadow.html", "modules/web/auth-callback.html",
                 "game/web/index.html", "apple/tests/paint-web.html"] {
        if let Ok(bytes) = std::fs::read(rust.join(name)) {
            docs.push(bytes);
        }
    }
    let parts = ["<script", ">", "</script>", "x", "<p>", " a='>'", "</scr", "ipt>", "é", "\n", ""];
    let mut rng = Rng(0x9e3779b97f4a7c15);
    for _ in 0..3000 {
        let n = rng.below(12);
        let mut doc = String::new();
        for _ in 0..n {
            doc.push_str(parts[rng.below(parts.len() as u64) as usize]);
        }
        docs.push(doc.into_bytes());
    }
    docs
}

fn k_failures(name: &str, sizes: &[u64], ceilings: &[u64]) -> Vec<String> {
    let mut dst = vec![0u8; 4096];
    let n = k::web_turns_failures(name.as_bytes(), sizes, ceilings, &mut dst).expect("K call");
    assert!(n >= 0, "K refused a 4 KiB buffer");
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < n as usize {
        let len = u32::from_le_bytes(dst[at..at + 4].try_into().unwrap()) as usize;
        out.push(String::from_utf8(dst[at + 4..at + 4 + len].to_vec()).unwrap());
        at += 4 + len;
    }
    out
}

fn failures() -> usize {
    let mut rng = Rng(0x2545f4914f6cdd1d);
    let names = ["todo", "", "turn-correctness", "é name", "a:b"];
    let mut cases = 0;
    for _ in 0..3000 {
        let pick = |rng: &mut Rng| match rng.below(6) {
            0 => 0,
            1 => u64::MAX,
            2 => rng.below(10),
            3 => rng.next(),
            _ => rng.below(100_000),
        };
        let sizes: Vec<u64> = (0..rng.below(6)).map(|_| pick(&mut rng)).collect();
        let ceilings: Vec<u64> = (0..rng.below(6)).map(|_| pick(&mut rng)).collect();
        let name = names[rng.below(names.len() as u64) as usize];
        let rust = script_bytes::script_failures(name, &sizes, &ceilings);
        let kk = k_failures(name, &sizes, &ceilings);
        if rust != kk {
            fail("failures", &format!("{name:?} {sizes:?} {ceilings:?}"), &format!("{rust:?}"), &format!("{kk:?}"));
        }
        cases += 1;
    }
    cases
}

fn unpublished() -> usize {
    let mut cases: Vec<String> = [
        "apps/notebook/app.contract", "apps/notebook-auth/app.contract",
        "contract/corpus/origin-collection-set.contract", "contract/corpus/origin-collection.contract",
        "apps//notebook/./app.contract/", "./apps/notebook/app.contract", "/apps/notebook/app.contract",
        "apps/notebook/../notebook/app.contract", "apps/notebook/app.contrac", "apps/notebook/app.contract/x",
        "", ".", "./", "/", "//", "apps", "apps/./././notebook//app.contract///",
        "contract/corpus/origin-collection.contract/.", "Apps/notebook/app.contract",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let pieces = ["apps", "notebook", "notebook-auth", "app.contract", "contract", "corpus",
                  "origin-collection.contract", "origin-collection-set.contract", ".", "..", ""];
    let mut rng = Rng(0x1234_5678_9abc_def1);
    for _ in 0..3000 {
        let mut s = String::new();
        if rng.below(4) == 0 {
            s.push_str(["/", "./", "//"][rng.below(3) as usize]);
        }
        let n = 1 + rng.below(4);
        for i in 0..n {
            if i > 0 {
                s.push_str(["/", "//", "/./"][rng.below(3) as usize]);
            }
            s.push_str(pieces[rng.below(pieces.len() as u64) as usize]);
        }
        if rng.below(4) == 0 {
            s.push('/');
        }
        cases.push(s);
    }
    for case in &cases {
        let rust = collections::unpublished(Path::new(case));
        let mut dst = vec![0u8; 128];
        let n = k::web_turns_unpublished(case.as_bytes(), &mut dst).expect("K call");
        let kk = (n > 0).then(|| String::from_utf8(dst[..n as usize].to_vec()).unwrap());
        if rust.map(str::to_string) != kk || n < 0 {
            fail("unpublished", case, &format!("{rust:?}"), &format!("{kk:?} {n}"));
        }
    }
    cases.len()
}

fn port() -> usize {
    use exact_diag::{Class, Diagnostic, Id, Severity};
    let ids = ["web.input-invalid", "web.input-invalid.x", "web.input-invali", "web.other", ""];
    let messages = [collections::PORT, "this target cannot open the origin collection: x",
                    "this target cannot open the origin collectio", "", "other"];
    let mut cases = 0;
    for id in ids {
        for message in messages {
            let mut d = Diagnostic::new(Id { name: "x", class: Class::Finding, severity: Severity::Error, title: "" }, message);
            d.id = id.to_string();
            let rust = collections::port(&d);
            let kk = k::web_turns_port(id.as_bytes(), message.as_bytes()).expect("K call");
            if rust != kk {
                fail("port", &format!("{id:?} {message:?}"), &rust.to_string(), &kk.to_string());
            }
            cases += 1;
        }
    }
    cases
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let rust = Path::new("@RUST@");
    let dir = Path::new(&std::env::var("TURNS_SCRATCH").unwrap()).to_path_buf();
    std::fs::create_dir_all(&dir).unwrap();
    let docs = script_docs(rust);
    let (docs, panics) = scripts(&docs, &dir);
    let failures = failures();
    let unpublished = unpublished();
    let port = port();
    println!("{{\"scripts\": {docs}, \"script_panics\": {panics}, \"failures\": {failures}, \"unpublished\": {unpublished}, \"port\": {port}}}");
}
