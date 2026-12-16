// Paths and ignore lists of tree.rs: `tree::relative` and `Ignore`.
use super::*;

pub(crate) fn gen_fs_path(rng: &mut Rng) -> String {
    let segs = ["", "repo", "repo2", "a", "b", "c", ".", "..", "x y", "é", "a.b", "..a"];
    let mut s = String::new();
    if rng.bool(3, 4) {
        s.push('/');
    }
    if rng.bool(1, 10) {
        s.push('/');
    }
    let n = rng.usize(5);
    for i in 0..n {
        if i > 0 {
            s.push_str(rng.pick(&["/", "//"]));
        }
        s.push_str(rng.pick(&segs));
    }
    if rng.bool(1, 4) {
        s.push('/');
    }
    s
}

pub(crate) fn fuzz_relative(total: usize, threads: usize) -> usize {
    run_parallel("tree::relative", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x4444_0000_0000_0004u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(8192, 65536, 8192);
        for idx in start..end {
            let root = gen_fs_path(&mut rng);
            let cwd = if rng.bool(1, 2) {
                format!("{}{}", root.trim_end_matches('/'), rng.pick(&["", "/a", "/a/b", "/..", "2"]))
            } else {
                gen_fs_path(&mut rng)
            };
            let target = gen_fs_path(&mut rng);
            let r = tree::relative(Path::new(&root), Path::new(&cwd), &target);
            let kv = kbuf.call(3, &json!([root, cwd, target]));
            let k: Option<String> = serde_json::from_value(kv).unwrap();
            if r != k {
                return Err(format!(
                    "idx={idx} root={root:?} cwd={cwd:?} target={target:?}\n  rust={r:?}\n  k   ={k:?}"
                ));
            }
        }
        Ok(())
    })
}

pub(crate) fn gen_gitignore(rng: &mut Rng) -> (String, String) {
    let lines = [
        "", " ", "\u{00a0}", "target", "target/", "  target/  ", "\u{00a0}target/\u{00a0}",
        "*.rs", "*.tmp/", "*", "*/", "*a*b", "*a/b", "*a?b", "*a[b]",
        "!keep", "#comment", "a/b", "a?b", "a[b]", "a*b", "foo.bar", "foo.bar/",
        ".hidden", "sub/dir/", "name//",
    ];
    let n = rng.usize(6);
    let mut text = String::new();
    for i in 0..n {
        if i > 0 {
            text.push_str(rng.pick(&["\n", "\r\n"]));
        }
        text.push_str(rng.pick(&lines));
    }
    let name = (*rng.pick(&[
        "target", ".git", ".hidden", "foo.rs", "foo.tmp", "a", "", "foo.bar", "x", "keep",
    ]))
    .to_string();
    (text, name)
}

pub(crate) fn fuzz_ignore(total: usize, threads: usize, work_dir: &Path) -> usize {
    run_parallel("tree::Ignore", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x9999_0000_0000_0009u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(32768, 131072, 32768);
        let root = thread_root(work_dir, "ignore", tid);
        for idx in start..end {
            let (text, name) = gen_gitignore(&mut rng);
            std::fs::write(root.join(".gitignore"), &text).unwrap();
            let (r_names, r_sufs, r_skip) = stock_tree::oracle_ignore(&root, &name);
            let raw = text.as_bytes().to_vec();
            let k_ig = kbuf.call_io(6, &json!(null), |req, _| match req {
                1 => (0, raw.clone()),
                _ => panic!("unexpected req {req}"),
            });
            let k_names: Vec<String> = serde_json::from_value(k_ig["names"].clone()).unwrap();
            let k_sufs: Vec<String> = serde_json::from_value(k_ig["suffixes"].clone()).unwrap();
            let k_skip = kbuf.call(7, &json!([k_ig, name])).as_bool().unwrap();
            if r_names != k_names || r_sufs != k_sufs || r_skip != k_skip {
                return Err(format!(
                    "idx={idx} text={text:?} name={name:?}\n  rust=({r_names:?}, {r_sufs:?}, {r_skip})\n  k   =({k_names:?}, {k_sufs:?}, {k_skip})"
                ));
            }
        }
        Ok(())
    })
}
