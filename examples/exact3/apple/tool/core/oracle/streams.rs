use std::path::{Path, PathBuf};
include!("artifact_reference.rs");
mod k {
    include!("abi/core.rs");
}

include!("generated.rs");
fn main() {
    let (invalid, deep) = boundaries();
    let (mut admitted, mut minimal) = (0, 0);
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut rng = 0x9417c25fu32;
    let mut matches = 0;
    let mut malformed = 0;
    let mut count = 0;
    for i in 0..n {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let (ok, nostd) = readers(i, rng);
        admitted += ok as usize;
        minimal += nostd as usize;
        let name = ["lib", "l\\u0069b", "other", "lib"][rng as usize & 3];
        let ext =
            ["a", "A", "a/", "a/./", "a/..", "rlib", "a.", "\\u0061"][(rng >> 2) as usize & 7];
        let path = [
            "a",
            "β",
            "/dir/",
            "x\\n",
            "\\ud83d\\ude00",
            "./.",
            "x\\u0000",
            "x\\\\",
        ][(rng >> 5) as usize & 7];
        let noise = [
            "0",
            "null",
            "[1,true]",
            r#"{"name":"other"}"#,
            "1e309",
            "[[]]",
            r#""str""#,
            "-0",
        ][(rng >> 8) as usize & 7];
        let last = [
            "",
            r#","reason":false"#,
            r#","target":{"name":"lib"}"#,
            r#","filenames":["z.a"]"#,
        ][(rng >> 11) as usize & 3];
        let mut line = format!(
            r#"{{"reason":"compiler-artifact","target":{{"name":"{name}"}},"filenames":[{noise},"{path}.{ext}","{i}.a"]{last}}}"#
        );
        if rng & 8192 != 0 {
            let pos = ((rng >> 14) as usize) % line.len();
            if line.is_char_boundary(pos) {
                line.insert(
                    pos,
                    [',', '"', '\n', '}', '[', '0', ' ', ':'][(rng >> 18) as usize & 7],
                );
                malformed += 1;
            }
        }
        if rng & 16384 != 0 {
            line.insert_str(0,"{\"reason\":\"compiler-artifact\",\"target\":{\"name\":\"lib\"},\"filenames\":[\"first.a\"]}\r\n");
        }
        let answer = artifact_archive(&line, "lib");
        let mut dst = [0u8; 256];
        let n = k::at_core_artifact(line.as_bytes(), b"lib", &mut dst).unwrap();
        let expected = answer
            .as_ref()
            .map_or(&[][..], |p| p.as_os_str().as_encoded_bytes());
        assert_eq!(n, expected.len() as i64, "{line:?}");
        assert_eq!(&dst[..n as usize], expected, "{line:?}");
        if n > 0 {
            matches += 1;
        }
        count += 1;
    }
    println!("{count} {matches} {malformed} {admitted} {minimal} {invalid} {deep}");
}
