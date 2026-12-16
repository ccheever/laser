#[path = "redact.rs"]
mod original;
#[cfg(adapted)]
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
#[cfg(adapted)]
#[path = "adapter/redact.rs"]
mod adapted;

use std::io::Write;
fn emit(f: &mut impl Write, data: &[u8]) {
    f.write_all(&(data.len() as u32).to_le_bytes()).unwrap();
    f.write_all(data).unwrap();
}
fn main() {
    let mut out = std::io::BufWriter::new(std::fs::File::create("answers.bin").unwrap());
    let data = std::fs::read("words.bin").unwrap();
    let mut items = Vec::new();
    let mut bytes = data.as_slice();
    while !bytes.is_empty() {
        let n = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        items.push(std::str::from_utf8(&bytes[4..n + 4]).unwrap());
        bytes = &bytes[n + 4..];
    }
    #[cfg(adapted)]
    if let Some(name) = std::env::args().nth(1) {
        let start = std::time::Instant::now();
        let mut checksum = 0;
        macro_rules! time {
            ($provider:ident) => {
                for _ in 0..100 {
                    for s in &items {
                        let result =
                            std::hint::black_box($provider::redact_text(std::hint::black_box(s)));
                        checksum += result.secret_matches
                            + result.high_entropy_hits
                            + result.redacted.len();
                        checksum += std::hint::black_box($provider::sanitize_repro_url(
                            std::hint::black_box(s),
                        ))
                        .map_or(0, |v| v.len());
                    }
                }
            };
        }
        if name == "k" {
            time!(adapted);
        } else {
            time!(original);
        }
        println!("{} {checksum}", start.elapsed().as_nanos());
        return;
    }
    for s in items {
        let a = original::redact_text(s);
        let u = original::sanitize_repro_url(s);
        #[cfg(adapted)]
        {
            let b = adapted::redact_text(s);
            assert_eq!(a.redacted, b.redacted, "{s:?}");
            assert_eq!(a.secret_matches, b.secret_matches, "{s:?}");
            assert_eq!(a.high_entropy_hits, b.high_entropy_hits, "{s:?}");
            assert_eq!(u, adapted::sanitize_repro_url(s), "{s:?}");
        }
        emit(&mut out, s.as_bytes());
        emit(&mut out, a.redacted.as_bytes());
        emit(&mut out, u.unwrap_or_default().as_bytes());
        out.write_all(&(a.secret_matches as u32).to_le_bytes())
            .unwrap();
        out.write_all(&(a.high_entropy_hits as u32).to_le_bytes())
            .unwrap();
    }
}
