// Same fields used by the unmodified File filter. This test also calls
// the actual membership ABI on bytes that can't form a Rust String.
struct File {
    library_packages: Vec<String>,
    components: Vec<Component>,
    library: Vec<String>,
}
struct Component { params: Params, slot: bool }
struct Params { identity: Option<String> }

fn check_membership() -> usize {
    let mut seed = 0x1139_0006u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    let mut count = 0;
    let mut text = Vec::new();
    let mut ends = Vec::new();
    let mut packages = Vec::new();
    let mut values = Vec::new();
    let mut file = File {
        library_packages: vec![], components: vec![], library: vec![],
    };
    for i in 0..1_000_000 {
        let mut key = vec![];
        if i < 256 {
            key.push(i as u8);
        } else if i == 256 {
            key.resize(u16::MAX as usize,b'p');
        } else {
            for _ in 0..next()%20 {
                key.push(b"aZ/kit\n\r\0#."[next() as usize%11]);
            }
            if i%3 == 0 { key.extend_from_slice("雪".as_bytes()); }
        }
        let mut identity = key.clone();
        match next()%6 {
            0 => identity.extend_from_slice(b"/"),
            1 => identity.extend_from_slice(b"//a#b"),
            2 => identity.extend_from_slice(b"2/a"),
            3 => identity.extend_from_slice(b"/a/v#Card"),
            4 => { identity.pop(); }
            _ => (),
        }
        let mut flags = [0xff];
        let mut rows = [u64::MAX];
        if std::str::from_utf8(&key).is_err() || std::str::from_utf8(&identity).is_err() {
            let bad = if std::str::from_utf8(&key).is_err() { &key } else { &identity };
            assert_eq!(k::cl_anatomy_membership(bad, &[bad.len() as u32], &[], &[],
                &[0], &[0], &[0], &[0], &mut flags, &mut rows), Ok(u32::MAX), "{i} {bad:?}");
        } else {
            let key = String::from_utf8(key).unwrap();
            let path = String::from_utf8(identity).unwrap();
            file.library_packages = vec![key.clone(),format!("{key}/a")];
            if next()%2 == 0 { file.library_packages.reverse(); }
            let slot = next()%2 == 0;
            let parts = (next()%2) as u8;
            let missing = next()%8 == 0;
            file.components.clear();
            file.components.push(Component {
                params: Params { identity: (!missing).then(||path.clone()) }, slot,
            });
            file.library = vec![if next()%2 == 0 { path.clone() } else { key }];
            text.clear();
            ends.clear();
            packages.clear();
            values.clear();
            let mut intern = |s: &str| {
                if let Some(id) = values.iter().position(|v| v==s) { return id as u32; }
                values.push(s.to_owned());
                text.extend_from_slice(s.as_bytes());
                ends.push(text.len() as u32);
                (ends.len()-1) as u32
            };
            for p in &file.library_packages { packages.push(intern(p)); }
            let export = intern(&file.library[0]);
            let id = if missing { u32::MAX } else { intern(&path) };
            let got = k::cl_anatomy_membership(&text,&ends,&packages,&[export],&[0],&[id],
                &[slot as u8],&[parts],&mut flags,&mut rows);
            let expected = reference_packages(&file);
            let want_flags = reference_flags(&file.components[0], &file, parts);
            assert_eq!((got,flags[0]),(Ok(expected.len() as u32),want_flags),
                       "{i} {:?} {path:?} {id} {export}",file.library_packages);
            if let Some((_,p)) = expected.first() {
                assert_eq!(rows[0],values.iter().position(|v|v==p).unwrap() as u64,
                           "{i} {:?} {path:?}", file.library_packages);
            }
        }
        count+=1;
    }
    count
}
