// Standalone native comparison. Both sides use exactly the same checked
// arguments and the same valid core Wasm, including private custom bytes.
#![allow(dead_code)]
mod module_cases;
mod module {
    include!(concat!(env!("TMPDIR"), "/drawing_module.rs"));
}
include!(concat!(env!("TMPDIR"), "/pixels.rs"));
#[path = "adapter/wire.rs"]
mod wire;
mod k {
    include!(concat!(env!("TMPDIR"), "/webdraw.rs"));
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}

mod drawing_layout {
    include!(concat!(env!("TMPDIR"), "/drawing_layout.rs"));
    use crate::{k, wire};
    // Exercise both selected and skipped calls. All expected layouts and
    // repeated-call errors come from Layout::read and Layout::difference.
    fn select(x: u32, args: &[SurfaceType], input: &[u8], dst: &mut [u8]) -> bool {
        let name = format!("λ-{x}");
        let mut chosen = Vec::new();
        wire::bytes(&mut chosen, name.as_bytes());
        let mut calls = Vec::new();
        wire::bytes(&mut calls, b"excluded");
        calls.extend([1, 1, 0, 0, 0, 0]);
        wire::bytes(&mut calls, &[]);
        let mut expected = chosen.clone();
        let other = x % 13 == 0;
        let reference = if other {
            vec![SurfaceType::Number]
        } else {
            args.to_vec()
        };
        let first = wire::wire(&reference);
        wire::bytes(&mut expected, &first);
        for values in [&first[..], input] {
            calls.extend(&chosen);
            calls.extend([0, 1, 0, 0, 0, 1]);
            wire::bytes(&mut calls, values);
        }
        let answer = Layout::read(&reference).and_then(|a| {
            Layout::read(args).and_then(|b| match b.difference(&a, "call", "first call") {
                Some(e) => Err(e),
                None => Ok(()),
            })
        });
        let mut info = [0u32];
        let n = k::web_draw_select_calls(&calls, &chosen, &mut info, dst).unwrap();
        let ok = answer.is_ok();
        if let Err(e) = answer {
            expected = format!("Drawer {name}: {e}").into_bytes();
        }
        assert_eq!(
            (info[0], n),
            (if ok { 0 } else { 5 }, expected.len() as i64),
            "{calls:?}"
        );
        assert_eq!(&dst[..n as usize], expected, "{calls:?}");
        ok
    }
    pub fn exercise(x: u32, dst: &mut [u8]) -> (bool, Option<bool>, bool) {
        use SurfaceType::*;
        let atom = match x % 7 {
            0 => Number,
            1 => Bool,
            2 => String,
            3 => Enum(vec![
                format!("word-{x}"),
                format!("λ🦀{}\n\t\u{301}", char::from((x >> 12) as u8)),
            ]),
            4 => Option,
            5 => Unit,
            _ => Number,
        };
        let mut args = vec![Record(vec![
            (format!("field-{x}"), atom),
            ("type".into(), Bool),
        ])];
        if x & 8 != 0 {
            args[0] = List(Box::new(args[0].clone()))
        }
        if x & 16 != 0 {
            args.push(List(Box::new(String)))
        }
        let input = wire::wire(&args);
        let selected = select(x, &args, &input, dst);
        let mut info = [0; 3];
        let n = k::web_layout_from_contract(&input, 0, 0, &mut info, dst).unwrap();
        let layout = match Layout::read(&args) {
            Err(e) => {
                assert_eq!(info[0], 5);
                assert_eq!(&dst[..n as usize], e.as_bytes());
                return (false, None, selected);
            }
            Ok(layout) => layout,
        };
        let signature = layout.descriptor();
        let mut writers = BTreeSet::new();
        layout.writers(&mut writers);
        let mask = writers
            .iter()
            .fold(0, |bits, k| bits | (1u32 << (*k as u32)));
        assert_eq!(info, [0, layout.fixed_input_bytes() as u32, mask]);
        assert_eq!(&dst[..n as usize], signature.as_bytes());
        let n = k::web_layout_rust(&input, &mut info, dst).unwrap();
        assert_eq!(&dst[..n as usize], layout.rust().as_bytes(), "{input:?}");
        let mut sig = match (x >> 7) % 12 {
            0 => format!(r#"{{"extra":{x},"args":[]}}"#),
            1 => format!(r#"{{"version":3,"args":[{{"Scalar":"bad{x}"}}]}}"#),
            2 => format!(r#"{{"args":[],"version":3,"other":[{{"n":{x}}}]}}"#),
            3 => format!(
                r#"{{"args":[{{"List":{{"List":{{"Record":[]}}}}}}],"version":3,"id":{x}}}"#
            ),
            4 => format!(r#"{{"version":{x},"version":3}}"#),
            5 => format!("{{\n \"other\":{x},\n"),
            _ if x & 32 == 0 => signature,
            _ => signature.replace("\"version\":3", "\"version\":2"),
        }
        .into_bytes();
        if x % 17 == 0 {
            sig.push((x >> 24) as u8 | 128);
        }
        let id = signature_id(&sig) ^ ((x >> 6) & 1);
        let error = layout.verify(&sig, id).err().unwrap_or_default();
        let n = k::web_draw_selected(&input, &sig, 1, id, dst).unwrap();
        assert_eq!(
            n,
            error.len() as i64,
            "{sig:?}, expected {error}, K {:?}",
            std::string::String::from_utf8_lossy(&dst[..n.max(0) as usize])
        );
        assert_eq!(&dst[..n as usize], error.as_bytes(), "{sig:?}");
        (true, Some(error.is_empty()), selected)
    }
}

fn main() {
    let (layout, sig, id) = drawing_layout::number();
    let run = r#"(func (export "draw_run") (param i32 i32 i32) (result i32) i32.const 0)"#;
    let mut bytes = module_cases::build(&sig, id, 1, 16384, run, "");
    // Patch a three-byte signed LEB in-place, preserving the field width.
    let at = bytes
        .windows(5)
        .position(|w| w == [0x41, 0x80, 0x80, 1, 0x0b])
        .unwrap()
        + 1;
    bytes.extend([0, 6, 1, b'x', 0, 0, 0, 0]);
    let tail = bytes.len() - 4;
    let mut dst = [0; 4096];
    let mut counts = [[0u32; 2]; 4];
    let mut x = 0x9e3779b9u32;
    while counts
        .iter()
        .any(|entry| entry.iter().sum::<u32>() < 1_000_000)
    {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let (ok, sig, selected) = drawing_layout::exercise(x, &mut dst);
        counts[0][ok as usize] += 1;
        counts[3][selected as usize] += 1;
        if let Some(valid) = sig {
            counts[1][valid as usize] += 1
        }
        let heap = x % 72000;
        bytes[at..at + 3].copy_from_slice(&[
            (heap as u8) | 128,
            ((heap >> 7) as u8) | 128,
            (heap >> 14) as u8,
        ]);
        bytes[tail..].copy_from_slice(&x.to_le_bytes());
        let pages = if x % 11 == 0 { 2 } else { 1 };
        let (status, pixels, data) = match module::check(&bytes, pages, &layout) {
            Ok(m) => (0, u32::from(m.pixels), m.bytes),
            Err(e) => (5, 0, e.into_bytes()),
        };
        let mut info = [0; 2];
        let n = k::web_draw_module(&bytes, &[0], pages as u32, &mut info, &mut dst).unwrap();
        assert_eq!(info, [status, pixels], "{bytes:?}");
        assert_eq!(&dst[..n as usize], data, "{bytes:?}");
        counts[2][(status == 0) as usize] += 1;
    }
    println!("{counts:?}");
}
