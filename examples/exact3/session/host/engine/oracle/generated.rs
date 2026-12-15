// Build in the reference session API package. It depends on serde_json
// and exact-session-host. No installed adapter participates.
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};
mod k {
    include!(concat!(env!("K_ABI"), "/port.rs"));
}

fn main() {
    let mut seed = 0xcafe5eed_u64;
    let (mut count, mut found, mut files) = (0, 0, 0);
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let b = (seed >> 40) as u8;
        let level = match i % 53 {
            0 => 126,
            1 => 127,
            _ => (seed >> 61) as usize,
        };
        let key = if seed & 16 == 0 {
            "forma"
        } else {
            r#"f\u006frma"#
        };
        let leaf = match i % 11 {
            0 => "true".into(),
            1 => "null".into(),
            2 => r#""""#.into(),
            3 => r#""\uD83C\uDF3F\n\u0000""#.into(),
            4 => format!(r#""\u{:04x}""#, seed & 65535),
            _ => format!(r#""{seed}/α.forma""#),
        };
        let mut s = format!(
            r#"{{"other":{}{}{},"{key}":{leaf}}}"#,
            "[".repeat(level),
            seed,
            "]".repeat(level)
        )
        .into_bytes();
        match i % 13 {
            0 => s = format!(r#"{{"forma":"one","{key}":{leaf}}}"#).into_bytes(),
            1 => s = format!("{{\n \"{key}\" : {leaf} \n}}").into_bytes(),
            2 => s.clear(),
            3 => s.truncate(seed as usize % s.len()),
            4 => s.insert(seed as usize % s.len(), b),
            5 => s = vec![b],
            6 => s = format!(r#"{{"forma":"yes","z":1e{}}}"#, seed % 500).into_bytes(),
            7 => s = format!(r#"{{"forma":"yes","forma":{{"k":{leaf}}}}}"#).into_bytes(),
            _ => {}
        }
        let expected = serde_json::from_slice::<serde_json::Value>(&s).ok();
        let wanted = expected
            .as_ref()
            .and_then(|v| v.get("forma")?.as_str())
            .map(str::as_bytes);
        let mut name = vec![0; s.len()];
        let n = k::se_design(&s, &mut name).unwrap_or_else(|e| panic!("case {i} {s:?} {e:?}"));
        let actual = if n == -2 {
            None
        } else {
            Some(&name[..usize::try_from(n).expect("capacity")])
        };
        assert_eq!(actual, wanted, "case {i} manifest {s:?}");
        found += usize::from(wanted.is_some());

        let mut file = match i % 7 {
            0 => b".exact".to_vec(),
            1 => b".forma".to_vec(),
            2 => vec![b],
            _ => format!("file-{seed}").into_bytes(),
        };
        if i % 7 >= 3 {
            file.insert(0, if b == b'/' { 48 } else { b.max(1) });
        }
        if i % 7 >= 5 {
            file.extend_from_slice(b".forma");
        }
        let directory = seed & 512 != 0;
        let path = Path::new(OsStr::from_bytes(&file));
        let action = if directory && !path.ends_with(".exact") {
            1
        } else if !directory && path.extension() == Some(OsStr::new("forma")) {
            3
        } else {
            2
        };
        assert_eq!(
            k::se_directory(2, 1, false, directory, &file).unwrap(),
            action,
            "case {i} file {file:?}"
        );
        files += usize::from(action == 3);
        let mut digest = [0; 16];
        assert!(k::se_digest(&s, &file, &mut digest).unwrap());
        assert_eq!(
            digest,
            exact_session_host::revision_of(&s, &file).as_bytes(),
            "case {i} {s:?} {file:?}"
        );
        count += 1;
    }
    println!("cases={count} designs={found} files={files}");
}
