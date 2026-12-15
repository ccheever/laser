// Deterministic differential probes for the byte-level public conversions.
#[path = "abi/proof.rs"]
mod k;
#[path = "adapter/ty.rs"]
mod ty;

use contract::lean;
use contract_types::Ty;
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};

fn main() {
    let mut seed = 0xc05e_0006_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as u32
    };
    let mut buf = vec![0; 65536];
    let mut invalid = 0;
    let mut count = 0;
    for i in 0..1_000_000u32 {
        let mut raw = Vec::new();
        if i < 256 {
            raw.push(i as u8);
        } else {
            for _ in 0..next() % 12 {
                match next() % 9 {
                    0 => raw.extend(b"/./"),
                    1 => raw.extend(b"/.."),
                    2 => raw.extend(b"//"),
                    3 => raw.extend("α水🔥".as_bytes()),
                    4 => raw.extend(b"\r\n\t\"\\"),
                    5 => raw.push(next() as u8),
                    _ => raw.push((next() % 128) as u8),
                }
            }
        }
        if i == 256 {
            raw = vec![0; 8192];
        }
        let path = Path::new(OsStr::from_bytes(&raw));
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .as_os_str()
            .as_bytes();
        let n = k::cli_proof_parent(&raw, &mut buf).unwrap();
        assert!(
            n == parent.len() as i64 && &buf[..parent.len()] == parent,
            "parent {i} {raw:?} {n} {parent:?}"
        );
        let display = format!("{}: denied", path.display());
        let n = k::cli_proof_io(&raw, b"denied", &mut buf).unwrap();
        assert!(
            n == display.len() as i64 && &buf[..display.len()] == display.as_bytes(),
            "io {i} {raw:?} {n} {display:?}"
        );
        let n = k::cli_string(&raw, &mut buf).unwrap();
        match std::str::from_utf8(&raw) {
            Ok(s) => {
                let answer = lean::string(s);
                assert!(
                    n == answer.len() as i64 && &buf[..answer.len()] == answer.as_bytes(),
                    "string {i} {raw:?} {n} {answer:?}"
                );
            }
            Err(_) => {
                invalid += 1;
                assert_eq!(n, -2, "utf8 {i} {raw:?}");
            }
        }
        let s = String::from_utf8_lossy(&raw).into_owned();
        let mut t = match next() % 13 {
            0 => Ty::Record(s),
            1 => Ty::TaggedEnum(s),
            2 => Ty::Enum(vec![s]),
            3 => Ty::Number,
            4 => Ty::String,
            5 => Ty::Bool,
            6 => Ty::Unit,
            7 => Ty::BoundedList(Box::new(Ty::Number), next()),
            8 => Ty::Action(None),
            9 => Ty::Action(Some(vec![Ty::Bool])),
            10 => Ty::Id(s, contract_syntax::IdCarrier::Number),
            11 => Ty::Id(s, contract_syntax::IdCarrier::String),
            _ => Ty::Unknown,
        };
        for _ in 0..if i == 257 { 256 } else { next() % 9 } {
            t = if next() % 2 == 0 {
                Ty::List(Box::new(t))
            } else {
                Ty::Option(Box::new(t))
            };
        }
        let mut a = ty::Types::default();
        let id = a.add(&t);
        let answer = lean::ty(&t);
        let n = k::cli_ty(id, &a.rows, &a.names, &a.text, &mut buf).unwrap();
        assert!(
            n == answer.len() as i64 && &buf[..answer.len()] == answer.as_bytes(),
            "ty {i} {t:?} {n} {answer:?}"
        );
        count += 1;
    }
    println!("{{\"per_entry\":{count},\"invalid_utf8\":{invalid},\"seed\":\"c05e0006\"}}");
}
