#[test]
fn fh_core_made() {
    use std::ffi::OsStr;
    use std::io::Write;
    use std::os::unix::ffi::OsStrExt;
    let mut out = fs::File::create(std::env::var_os("FH_MADE_TRACE").unwrap()).unwrap();
    let paths: &[&[u8]] = &[
        b"", b".", b"./", b"/", b"//", b"/./", b"..", b"../", b"/..", b"./a", b"././a", b"a",
        b"a///.", b"/a", b"//a/", b"a/b", b"a//./b/", b"b", b"a/..", b"a/../b", b".a", b"\xff",
        b"\xff/.", b"ab", b"ab/", b"ac",
    ];
    let hex = |s: &[u8]| s.iter().map(|b| format!("{b:02x}")).collect::<String>();
    for a in paths {
        let parent = Path::new(OsStr::from_bytes(a)).parent();
        let len = parent.map_or(u32::MAX, |p| p.as_os_str().as_bytes().len() as u32);
        writeln!(out, "parent {len} :{}", hex(a)).unwrap();
        for b in paths {
            let same = Path::new(OsStr::from_bytes(a)) == Path::new(OsStr::from_bytes(b));
            writeln!(out, "same {} :{} :{}", u8::from(same), hex(a), hex(b)).unwrap();
        }
    }
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let f = dir.join("x");
    let g = dir.join("y");
    let alt = dir.join(".//x");
    let mut names = Names::default();
    let mut submit = |n: &mut Names, op, from: &Path, to: &Path| {
        let mut inputs = n.made.clone();
        inputs.push(from.to_owned());
        if op == 11 {
            inputs.push(to.to_owned());
        }
        match op {
            2 => drop(n.fresh(from).unwrap()),
            9 => n.unlink(&from.to_owned()).unwrap(),
            11 => n.rename(&from.to_owned(), &to.to_owned()).unwrap(),
            _ => unreachable!(),
        }
        write!(out, "made {op} {} {}", inputs.len(), n.made.len()).unwrap();
        for p in inputs.iter().chain(n.made.iter()) {
            let bytes = &p.as_os_str().as_bytes()[dir.as_os_str().as_bytes().len()..];
            write!(out, " {}", hex(bytes)).unwrap();
        }
        writeln!(out).unwrap();
    };
    submit(&mut names, 2, &f, &f);
    submit(&mut names, 2, &g, &g);
    submit(&mut names, 11, &alt, &g);
    submit(&mut names, 2, &alt, &alt);
    submit(&mut names, 9, &g, &g);
    submit(&mut names, 11, &f, &g);
    submit(&mut names, 9, &g, &g);
    fs::write(&f, b"").unwrap();
    submit(&mut names, 11, &f, &g);
    submit(&mut names, 9, &g, &g);
}
