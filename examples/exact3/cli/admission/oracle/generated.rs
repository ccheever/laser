#![allow(dead_code)]
mod k {
    include!(env!("XCLI_BINDINGS"));
}
include!("parse.rs");
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;
include!("shape.rs");

fn main() {
    let mut seed = 0xca229dbbaffc0081u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 32) as u32
    };
    let mut tmp = [0; 2048];
    let mut d = [0; 2048];
    let mut accepted = 0;
    let mut paths = 0;
    for i in 0..1000000u32 {
        let n = next();
        let name = format!(
            "dir/{i}{}",
            [
                ".contract",
                ".Contract",
                "",
                ".contract/",
                "/../x.contract",
                "/.contract",
                "/x.contract/.",
                "/.."
            ][n as usize % 8]
        );
        let src = format!("\n\0é🐳\t{n}");
        let field = json!({"path":name,"source":src});
        let mut raw = match n % 12 {
            0 => json!([[[name, src]]]),
            1 => json!({"buffers":[field,field]}),
            2 => json!({"buffers":[{"path":name,"source":n}]}),
            3 => json!({"buffers":[{"source":src}]}),
            4 => json!({"buffers":[field],"bad":n}),
            5 => json!({"buffers":[[name,src]]}),
            6 => json!({"buffers":[{"path":name,"source":src,"more":false}]}),
            7 => json!({"buffers":[]}),
            _ => json!({"buffers":[field]}),
        }
        .to_string();
        if i % 11 == 0 {
            raw = raw.replace("path", "p\\u0061th");
        }
        if i % 13 == 0 {
            raw.truncate(raw.floor_char_boundary((next() as usize) % raw.len()));
        }
        if i % 17 == 0 {
            raw = raw.replace("\"source\":", "\"source\":\"a\",\"source\":");
        }
        if i % 19 == 0 {
            raw.push('!');
        }
        let expected = serde_json::from_str::<BufferSet>(&raw);
        let len = k::xcli_check_buffers(raw.as_bytes(), &mut tmp, &mut d).unwrap();
        assert!(len >= 0);
        assert_eq!(len > 0, expected.is_ok(), "case {i} {raw}");
        if let Ok(set) = expected {
            accepted += 1;
            let mut r = Reader(&d[..len as usize]);
            assert_eq!(r.num(), set.buffers.len());
            let mut rows = vec![k::XcliBuffer::default(); set.buffers.len()];
            let loan = k::XcliBufferSet {
                first: 0,
                count: rows.len() as u32,
            };
            assert!(k::xcli_buffer_index(loan, &d[..len as usize], &mut rows).unwrap());
            for (b, row) in set.buffers.into_iter().zip(rows) {
                assert_eq!(
                    Reader(&d[row.path as usize..]).text(),
                    b.path.to_str().unwrap()
                );
                assert_eq!(Reader(&d[row.source as usize..]).text(), b.source);
                assert_eq!(r.text(), b.path.to_str().unwrap());
                assert_eq!(r.text(), b.source);
            }
            assert!(r.0.is_empty());
        }
        let path = std::path::Path::new(&name);
        let valid = path.extension().is_some_and(|ext| ext == "contract");
        let cwd = if i % 7 == 0 { "." } else { "dir/" };
        let len =
            k::xcli_check_overlay(cwd.as_bytes(), name.as_bytes(), 0, &mut tmp, &mut d).unwrap();
        let mut r = Reader(&d[..usize::try_from(len).unwrap()]);
        assert_eq!(r.num(), usize::from(valid));
        if valid {
            paths += 1;
            assert_eq!(
                r.0,
                std::path::Path::new(cwd)
                    .join(path)
                    .as_os_str()
                    .as_encoded_bytes()
            );
        } else {
            assert_eq!(r.text(), "Each buffer needs a .contract file path.");
        }
    }
    println!(
        "{}",
        json!({"buffers":accepted,"paths":paths,"cases":1000000})
    );
}
