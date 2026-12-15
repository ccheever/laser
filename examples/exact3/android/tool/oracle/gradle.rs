fn gradle_cases() {
    use std::os::unix::ffi::OsStrExt;
    use std::{ffi::OsStr, path::Path};
    fn case(root: &[u8], source: &[u8], save: bool) {
        let expected = Path::new(OsStr::from_bytes(source))
            .strip_prefix(OsStr::from_bytes(root))
            .ok()
            .map(|p| p.as_os_str().as_bytes());
        let span = crate::ffi::at_gradle_relative(root, source).unwrap();
        let (lo, hi) = ((span >> 32) as usize, span as u32 as usize);
        assert_eq!(
            (lo <= hi).then(|| &source[lo..hi]),
            expected,
            "{root:?}, {source:?}"
        );
        if save {
            let repr = |v: &[u8]| v.iter().map(|b| format!("\\x{b:02x}")).collect::<String>();
            let mut answer=format!("let span=at_gradle_relative(sdk: b\"{}\",path: s)|let a=as_u32(span>>32)|let b=as_u32(span)|",repr(root));
            if let Some(result) = expected {
                answer += &format!(
                    "return a<=b and b<=s.len and b-a=={} and s.eq_at(a,b\"{}\")",
                    result.len(),
                    repr(result)
                );
            } else {
                answer += "return a>b"
            }
            emit("gradle_path", source, answer);
        }
    }
    for r in ["", "/", "a", "a/", "a/.", "./", "/a", "a/b", "a/..", "aa"] {
        for s in [
            "", "a", "/", "a///b/.", "a/b/./c", "a/...", "a/../dir", "./a", "/a/", "//a/.//x", "ab",
        ] {
            case(r.as_bytes(), s.as_bytes(), true);
        }
    }
    case(b"a", b"a/\xff", true);
    let mut seed = 0x21ac843271u64;
    let mut total = 0;
    for i in 0..1000000 {
        let mut buf = [0; 56];
        let n = i % 57;
        for b in &mut buf[..n] {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            *b = b"a././/b\xff"[(seed >> 32) as usize % 8];
        }
        let path = &buf[..n];
        let root = &buf[..(seed >> 32) as usize % (n + 1)];
        case(root, path, false);
        total += 1;
    }
    eprintln!("COUNT gradle_relative {total}");
    let src = include_str!(env!("AT_GRADLE"));
    let script = src
        .split_once("const EXPORT: &str = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    let cmd="gradle\0--offline\0--build-cache\0--no-daemon\0--max-workers=2\0--console=plain\0--dependency-verification=strict\0--init-script\0:exactExport";
    for part in cmd.split('\0') {
        assert!(src.contains(part))
    }
    for (i, v) in [
        "SDK",
        "gradle.lockfile",
        "gradle/verification-metadata.xml",
        "build.gradle",
        "build.gradle.kts",
        "export.gradle",
        "graph.json",
        script,
        cmd,
        "android/SDK needs {}. Run Gradle with --write-locks --write-verification-metadata sha256.",
        "android/SDK needs a Gradle library build",
        "Gradle did not export android/SDK's locked runtime classpath",
        "android/SDK offline Gradle build failed: ",
        "android/SDK requires Gradle on PATH: ",
        "invalid Android SDK input",
    ]
    .into_iter()
    .enumerate()
    {
        if i != 8 {
            assert!(src.contains(&v.replace("{}.", "{required}.")))
        }
        bytes_case(
            "gradle_text",
            b"",
            v.as_bytes(),
            &format!("at_gradle_text(id: {i},edit dst: dst.as_mut_slice())"),
            false,
        );
    }
}
