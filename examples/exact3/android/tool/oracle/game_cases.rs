fn case(data: &[u8], save: bool) {
    let result = measure(data);
    assert_eq!(result, mixed::measure(data));
    if !save {
        return;
    }
    let mut tail = String::new();
    let code = match result {
        Ok((s, lib, [a, b])) => {
            let offset = |v: &[u8]| (v.as_ptr() as usize - data.as_ptr() as usize) as u64;
            for (i, n) in [
                s.apk,
                s.library,
                s.dex,
                s.resources,
                s.shaders[0],
                s.shaders[1],
                s.signature,
                s.zip_overhead,
                offset(lib),
                offset(a),
                offset(b),
            ]
            .into_iter()
            .enumerate()
            {
                tail += &format!(" and sizes[{i}]=={n}");
            }
            0
        }
        Err(e) if e.starts_with("game APK ZIP") => 1,
        Err(e) if e.starts_with("game APK signature") => 2,
        Err(e) if e.starts_with("duplicate") => 3,
        Err(e) if e.starts_with("unexpected") => 4,
        Err(e) if e.contains("must be stored") => 5,
        Err(e) if e.starts_with("classes.dex") => 6,
        Err(e) if e.starts_with(LIBRARY) => 7,
        Err(e) if e.contains("baked Vulkan") => 8,
        Err(e) if e.starts_with("the game APK has no") => 9,
        Err(e) => panic!("{e}"),
    };
    emit("game",data,format!("var slots: FixedArray[u32,64]=fixed_new()|var buf: FixedArray[u8,256]=fixed_new()|var sizes: FixedArray[u64,11]=fixed_new()|var p: FixedArray[u32,8]=fixed_new()|return at_game(data: s,edit buffer: buf.as_mut_slice(),edit slots: slots.as_mut_slice(),edit totals: sizes.as_mut_slice(),edit detail: p.as_mut_slice())=={code}{tail}"))
}
pub fn cases() {
    use packages::*;
    let mut bytes = package("", &[]);
    case(&bytes, true);
    case(&[], true);
    for name in [
        "classes.dex",
        "AndroidManifest.xml",
        "resources.arsc",
        LIBRARY,
        DRIFT,
        GREYBOX,
    ] {
        case(&package(name, &[]), true);
        case(&stored_package("", &[], name), true);
    }
    for name in [DRIFT, GREYBOX, LIBRARY, "classes.dex"] {
        case(&package("", &[(name, b"")]), true)
    }
    case(&package("", &[(LIBRARY, &fixture_elf(4096))]), true);
    case(
        &package("", &[("classes.dex", &dex("other.Activity"))]),
        true,
    );
    let mut duplicate = dex(ACTIVITY);
    duplicate.splice(0x98..0x98, [0; 32]);
    let n = duplicate.len() as u32;
    duplicate[32..36].copy_from_slice(&n.to_le_bytes());
    duplicate[96] = 2;
    duplicate[112] = 0xb8;
    case(&package("", &[("classes.dex", &duplicate)]), true);
    for name in ["hello", "AndroidManifest.xml"] {
        let entries = [
            ("AndroidManifest.xml", &b"a"[..], 0),
            (name, b"b", 0),
            ("resources.arsc", b"c", 0),
        ];
        case(&zip(&entries, true, None), true);
    }
    let mut state = 127u64;
    let mut total = 0;
    for _ in 0..1000000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let i = (state >> 32) as usize % bytes.len();
        bytes[i] ^= state as u8;
        case(&bytes, false);
        bytes[i] ^= state as u8;
        total += 1;
    }
    eprintln!("COUNT game {total}");
}
