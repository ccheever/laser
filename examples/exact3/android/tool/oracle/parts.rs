fn emit(tag: &str, bytes: &[u8], answer: String) {
    let raw = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
    println!("{tag} {raw} {answer}");
}

fn lit(v: &[u8]) -> String {
    format!("b\"{}\"", v.iter().map(|b| format!("\\x{b:02x}")).collect::<String>())
}
fn measure_case(data: &[u8], hello: bool, delivery: bool, save: bool) {
    let product = if hello {
        Product::Hello
    } else {
        Product::Reference
    };
    let result = measure(data, product, delivery);
    assert_eq!(
        result,
        adapted::measure(data, product, delivery),
        "{data:?}"
    );
    if !save {
        return;
    }
    let mut code = 0;
    let mut checks = String::new();
    match result {
        Ok(s) => {
            for (i, n) in [
                s.apk,
                s.library,
                s.dex,
                s.resources,
                s.plan,
                s.signature,
                s.zip_overhead,
            ]
            .into_iter()
            .enumerate()
            {
                checks.push_str(&format!(" and sizes[{i}]=={n}"));
            }
        }
        Err(e) => {
            let reasons = [
                "APK ZIP directory",
                "APK signature",
                "APK ZIP data",
                "duplicate APK",
                "native library must be stored",
                "unexpected APK",
                "APK entries",
                "unused",
                "native library must be an ELF",
                "native library has no",
                "PT_LOAD #0",
                "PT_LOAD #1",
            ];
            code = reasons.iter().position(|r| e.starts_with(r)).unwrap() + 1;
            // Rust names the entry in these two texts; K reports its span.
            if code == 4 || code == 6 {
                let name = e.split_once(" entry ").unwrap().1.rsplit_once("; ").unwrap().0;
                checks.push_str(&format!(" and problem[1]=={} and s.eq_at(problem[0],{})", name.len(), lit(name.as_bytes())));
            }
        }
    }
    emit("apk",data,format!("var sizes: FixedArray[u64,7]=fixed_new()|var problem: FixedArray[u32,2]=fixed_new()|return at_measure(data: s,hello: {hello},delivery: {delivery},edit sizes: sizes.as_mut_slice(),edit problem: problem.as_mut_slice())=={code}{checks}"));
}
fn game_case(bytes: &[u8], save: bool) {
    let shader = shader_bundle("v", bytes);
    let asset = asset_bundle("a", bytes);
    assert_eq!(shader, adapted::shader_bundle("v", bytes));
    assert_eq!(asset, adapted::asset_bundle("a", bytes));
    if save {
        emit(
            "game",
            bytes,
            format!(
                "return at_shader(s)=={} and at_asset(s)=={}",
                shader.is_ok(),
                asset.is_ok()
            ),
        );
    }
}
fn text_case(s: &str, save: bool) {
    let media = if is_bundled_image_asset(s) {
        1
    } else if is_bundled_video_asset(s) {
        2
    } else if is_bundled_font_asset(s) {
        3
    } else {
        0
    };
    assert_eq!(is_bundled_image_asset(s),adapted::is_bundled_image_asset(s),"{s:?}");
    assert_eq!(is_bundled_video_asset(s),adapted::is_bundled_video_asset(s),"{s:?}");
    assert_eq!(is_bundled_font_asset(s),adapted::is_bundled_font_asset(s),"{s:?}");
    let idx = dex_entry_index(s);
    let package = normalize_package(s);
    assert_eq!(package, adapted::normalize_package(s), "{s:?}");
    assert_eq!(idx, adapted::dex_entry_index(s), "{s:?}");
    assert_eq!(media, ffi::at_media(s.as_bytes()).unwrap(), "{s:?}");
    let digest = signer(s);
    assert_eq!(digest, adapted::signer(s));
    if save {
        let span = digest
            .map(|d| {
                let pos = s.find(&format!("digest: {d}")).unwrap() + 8;
                ((pos as u64) << 32) | (pos + d.len()) as u64
            })
            .unwrap_or(1u64 << 32);
        let p = package
            .map(|p| format!("n=={} and dst.as_slice().eq_at(0,b{p:?})", p.len()))
            .unwrap_or("n== -1".into());
        emit("text",s.as_bytes(),format!("var dst: FixedArray[u8,128]=fixed_new()|let n=at_package(s:,edit dst: dst.as_mut_slice())|return {p} and at_dex_index(s)=={} and at_media(s)=={media} and at_signer(s)=={span}",idx.unwrap_or(0)));
    }
}
fn args_case(args: &[&str], save: bool) {
    let rest: Vec<_> = args.iter().map(std::ffi::OsString::from).collect();
    let r = parse_verify_hybrid_args(&rest, "usage");
    let k = adapted::parse_verify_hybrid_args(&rest, "usage");
    assert_eq!(format!("{r:?}"), format!("{k:?}"), "{args:?}");
    if !save {
        return;
    }
    let mut body =
        "var offsets: FixedArray[u32,32]=fixed_new()|var opts: FixedArray[u32,10]=fixed_new()|"
            .to_owned();
    let mut n = 0;
    for (i, arg) in args.iter().enumerate() {
        n += arg.len();
        body.push_str(&format!("offsets[{}]={n}|", i + 1));
    }
    let call = format!(
        "at_parse_args(data: s,starts: offsets.as_slice().take({}),edit opts: opts.as_mut_slice())",
        args.len() + 1
    );
    match r {
        Err(error) => {
            let reasons = [
                "missing APK",
                "missing path after --app-dir",
                "missing package",
                "missing world",
                "missing path after --unstripped-android",
                "missing path after --unstripped-surface",
                "conflicting",
                "unknown",
            ];
            body.push_str(&format!(
                "return {call}=={}",
                reasons.iter().position(|s| error.starts_with(s)).unwrap() + 1
            ));
            // The unknown flag is named by its argv position.
            if let Some(p) = args.iter().position(|a| error.starts_with(&format!("unknown verify-hybrid flag {a:?};"))) {
                body.push_str(&format!(" and opts[0]=={p}"));
            }
        }
        Ok(o) => {
            let index = |s: Option<&str>| {
                s.map(|s| args.iter().rposition(|&x| x == s).unwrap() + 1)
                    .unwrap_or(0)
            };
            let opts = [
                1,
                index(o.app_dir.as_ref().and_then(|p| p.to_str())),
                index(o.package_override.as_deref()),
                index(o.world_override.as_ref().and_then(|s| s.as_deref())),
                index(o.unstripped_android.as_ref().and_then(|p| p.to_str())),
                index(o.unstripped_surface.as_ref().and_then(|p| p.to_str())),
                o.allow_cleartext as usize,
                o.expect_dynamic_colours as usize,
                match o.expect_native_views {
                    None => 0,
                    Some(true) => 1,
                    Some(false) => 2,
                },
                o.world_override.is_some() as usize,
            ];
            body.push_str(&format!("return {call}==0"));
            for (i, x) in opts.iter().enumerate() {
                body.push_str(&format!(" and opts[{i}]=={x}"))
            }
        }
    }
    emit("args", args.concat().as_bytes(), body);
}
// Inputs of 4 GiB or more. Sparse zero-initialized allocations touch only
// the pages written; entry data is compared by address and length.
#[cfg(target_pointer_width = "64")]
fn wide_cases() {
        let mut large = vec![0u8; (1usize << 32) + 1];
        for len in [large.len(), large.len() - 1, large.len() - 2] {
            let data = &large[..len];
            let expected = measure(data, Product::Hello, false);
            assert_eq!(
                expected,
                Err("APK ZIP directory is malformed; rebuild the APK".into())
            );
            assert_eq!(
                adapted::measure(data, Product::Hello, false),
                expected,
                "len {len}"
            );
        }
        // Relocate the same signed fixture beyond the 32-bit size limit.
        // Only the central directory, footer and signature need new offsets.
        let original = fixtures::archive(0, 16384, true);
        let (_, cd, _) = directory(&original).unwrap();
        let block = signature(&original, cd).unwrap();
        let shifted = large.len() - (original.len() - cd);
        large[..cd - block].copy_from_slice(&original[..cd - block]);
        large[shifted - block..].copy_from_slice(&original[cd - block..]);
        let off = large.len() - 6;
        large[off..off + 4].copy_from_slice(&(shifted as u32).to_le_bytes());
        let expected = measure(&large, Product::Hello, false);
        assert!(expected.is_ok(), "{expected:?}");
        assert_eq!(adapted::measure(&large, Product::Hello, false), expected);
        assert_eq!(adapted::directory_in_range(&large, 3, 6), directory(&large));
        drop(large);
        // A signature length word with a nonzero high half: Rust refuses it.
        // A reader that dropped or shifted the high half would find a block
        // 2 GiB long, so the 3 GiB input carries a start word for that block.
        let len = 3usize << 30;
        let mut wide = vec![0u8; len];
        let n = (1u64 << 32) + 24;
        wide[len - 24..len - 16].copy_from_slice(&n.to_le_bytes());
        wide[len - 16..].copy_from_slice(b"APK Sig Block 42");
        for shifted in [(1u64 << 31) + 24, 24] {
            let start = len - shifted as usize - 8;
            wide[start..start + 8].copy_from_slice(&shifted.to_le_bytes());
        }
        assert_eq!(signature(&wide, len), None);
        assert_eq!(adapted::signature(&wide, len), None);
    
    wide_boundaries();
    wide_indices();
    // Text one byte under the u32 slice limit: the attribute reader's span
    // buffer starts small, so K answers as Rust does. The scan reads 4 GiB,
    // so the edge-control binaries (which always set AT_SKIP) leave it out.
    if std::env::var_os("AT_SKIP").is_none() {
        let mut text = vec![0u8; u32::MAX as usize];
        let tail = b"\nE: manifest\n  A: http://schemas.android.com/apk/res/android:x=1\n";
        let at = text.len() - tail.len();
        text[at..].copy_from_slice(tail);
        let tree = std::str::from_utf8(&text).unwrap();
        for (element, name) in [("E: manifest", "x"), ("E: application", "x")] {
            assert_eq!(adapted::attribute(tree, element, name), attribute(tree, element, name), "{element}");
        }
        assert_eq!(attribute(tree, "E: manifest", "x"), Some(vec!["1"]));
    }
}

// The signed fixture relocated so its central directory starts at `at`.
#[cfg(target_pointer_width = "64")]
fn relocated(at: usize) -> Vec<u8> {
    let original = fixtures::archive(0, 16384, true);
    let (_, cd, _) = directory(&original).unwrap();
    let block = signature(&original, cd).unwrap();
    let mut large = vec![0u8; at + (original.len() - cd)];
    large[..cd - block].copy_from_slice(&original[..cd - block]);
    large[at - block..].copy_from_slice(&original[cd - block..]);
    let off = large.len() - 6;
    large[off..off + 4].copy_from_slice(&(at as u32).to_le_bytes());
    large
}

// The ZIP32 limits of the footer: the directory at the last ZIP32 offset and
// near it, the footer exactly at 2^32 and next to it, and offset and size both
// u32::MAX. Every valid APK here is longer than 2^32 + 22 bytes or ends at it.
#[cfg(target_pointer_width = "64")]
fn wide_boundaries() {
    let original = fixtures::archive(0, 16384, true);
    let (end, cd, _) = directory(&original).unwrap();
    let size = end - cd;
    let limit = u32::MAX as usize;
    for at in [limit, limit - 1, limit - 300, (1 << 32) - size, (1 << 32) - size - 1, (1 << 32) - size + 1] {
        let apk = relocated(at);
        let expected = measure(&apk, Product::Hello, false);
        assert!(expected.is_ok(), "{at} {expected:?}");
        assert_eq!(adapted::measure(&apk, Product::Hello, false), expected, "{at}");
        assert_eq!(adapted::directory_in_range(&apk, 3, 6), directory(&apk), "{at}");
        // One byte more or less in the footer's directory size.
        let mut apk = apk;
        let field = apk.len() - 22 + 12;
        for delta in [1u32, u32::MAX] {
            let old = u32::from_le_bytes(apk[field..field + 4].try_into().unwrap());
            apk[field..field + 4].copy_from_slice(&old.wrapping_add(delta).to_le_bytes());
            assert_eq!(adapted::directory_in_range(&apk, 3, 6), directory(&apk), "{at} {delta}");
            assert_eq!(adapted::measure(&apk, Product::Hello, false), measure(&apk, Product::Hello, false), "{at} {delta}");
            apk[field..field + 4].copy_from_slice(&old.to_le_bytes());
        }
    }
    // Offset and size both u32::MAX: the footer ends 2^33 - 2 bytes in.
    let end = (1usize << 33) - 2;
    let mut both = vec![0u8; end + 22];
    both[end..end + 8].copy_from_slice(b"PK\x05\x06\0\0\0\0");
    both[end + 8..end + 12].copy_from_slice(&[3, 0, 3, 0]);
    both[end + 12..end + 20].copy_from_slice(&[0xff; 8]);
    let expected = directory_in_range(&both, 3, 6);
    assert_eq!(expected, Some((end, u32::MAX as usize, 3)));
    assert_eq!(adapted::directory_in_range(&both, 3, 6), expected);
    assert_eq!(adapted::measure(&both, Product::Hello, false), measure(&both, Product::Hello, false));
    // The same footer one byte later than offset plus size.
    assert_eq!(adapted::directory_in_range(&both[1..], 3, 6), directory_in_range(&both[1..], 3, 6));
}

// signature and entry with a directory or payload end of 2^32 or more.
#[cfg(target_pointer_width = "64")]
fn wide_indices() {
    fn fields((e, k): (Entry<'_>, usize)) -> (&str, u16, usize, usize, usize, usize) {
        (e.name, e.method, e.uncompressed_len, e.data.as_ptr() as usize, e.data.len(), k)
    }
    let top = (1usize << 32) + 64;
    let mut buf = vec![0u8; top];
    for j in [(1usize << 32) - 1, 1 << 32, (1 << 32) + 1, (1 << 32) + 40] {
        for (n, head) in [(24u64, 24u64), (24, 25), (1 << 31, 1 << 31), (j as u64 - 8, j as u64 - 8), (j as u64 - 7, 0)] {
            buf[j - 24..j - 16].copy_from_slice(&n.to_le_bytes());
            buf[j - 16..j].copy_from_slice(b"APK Sig Block 42");
            if let Some(start) = j.checked_sub(n as usize + 8) {
                buf[start..start + 8].copy_from_slice(&head.to_le_bytes());
            }
            assert_eq!(adapted::signature(&buf, j), signature(&buf, j), "{j} {n} {head}");
            if let Some(start) = j.checked_sub(n as usize + 8) {
                buf[start..start + 8].fill(0);
            }
        }
        buf[j - 24..j].fill(0);
    }
    // One stored entry at a ZIP32 offset whose data runs past 2^32.
    let name = b"a";
    for (pos, size, payload_end) in [
        ((1usize << 32) - 40, 16u32, (1usize << 32) + 1),
        ((1 << 32) - 40, 16, (1 << 32) - 40 + 31 + 16),
        ((1 << 32) - 40, 16, (1 << 32) - 40 + 31 + 15),
        (0, u32::MAX, (1 << 32) + 30),
        (0, u32::MAX, (1 << 32) + 29),
        ((1 << 32) - 1, 0, (1 << 32) + 30),
        ((1 << 32) - 1, 0, (1 << 32) + 31),
        ((1 << 32) - 40, 16, 1 << 32),
    ] {
        let mut common = Vec::new();
        common.extend_from_slice(&20u16.to_le_bytes());
        common.extend_from_slice(&[0; 8]);
        common.extend_from_slice(&[1, 2, 3, 4]);
        common.extend_from_slice(&size.to_le_bytes());
        common.extend_from_slice(&size.to_le_bytes());
        common.extend_from_slice(&(name.len() as u16).to_le_bytes());
        common.extend_from_slice(&0u16.to_le_bytes());
        let mut central = b"PK\x01\x02\x14\0".to_vec();
        central.extend_from_slice(&common);
        central.extend_from_slice(&[0; 10]);
        central.extend_from_slice(&(pos as u32).to_le_bytes());
        central.extend_from_slice(name);
        let mut local = b"PK\x03\x04".to_vec();
        local.extend_from_slice(&common);
        local.extend_from_slice(name);
        buf[pos..pos + local.len()].copy_from_slice(&local);
        assert_eq!(
            adapted::entry(&buf, payload_end, &central).map(fields),
            entry(&buf, payload_end, &central).map(fields),
            "{pos} {size} {payload_end}"
        );
        buf[pos..pos + local.len()].fill(0);
    }
}

fn main() {
    #[cfg(target_pointer_width = "64")]
    wide_cases();
    assert_eq!(
        parse_verify_hybrid_args(&[], "usage").is_err(),
        ffi::at_parse_args(b"", &[0], &mut [0; 10]).unwrap() != 0
    );
    zip_extent_cases();
    parts_count_cases();
    apk_flip_table();
    elf_flip_table();
    text_tables();
    symbol_tables();
    needle_tables();
    sort_tables();
    signer_table();
    hybrid_tables();
    symbol_line_cases();
    launch_number_cases();
    signature_length_cases();
    directory_count_cases();
    entry_field_cases();
    apk_matrix_cases();
    elf_edge_cases();
    generated_cases();
    app_cases();
    vector_cases();
    inspect_vectors();
    hosts::host_cases();
    selectors::cases();
    game_ref::cases();
    game_ref::tables();
    rows::fixture_cases();
    rows::cases();
    rows::generated();
    dex_inputs();
    dex_tables();
    let mut zero = fixtures::bundle(b"ok");
    zero[8] = 0;
    game_case(&zero, true);
    zero.drain(12..72);
    game_case(&zero, true);
    for pos in [80, 94] {
        let mut bad = fixtures::bundle(b"ok");
        bad[pos] = 0;
        game_case(&bad, true);
    }
    text_case(
        "Signer certificate SHA-256 digest: \nSigner certificate SHA-256 digest: abc",
        true,
    );
    use fixtures::{archive, archive_with_descriptor, archive_with_entries, bundle, zip};
    // Rust's structural check accepts overlapping payloads. Make the
    // accounted payload exactly equal to the archive, then one byte over.
    let mut overlap = zip(
        &[
            ("classes.dex", b"x", 0),
            ("AndroidManifest.xml", &[0; 300], 0),
            ("resources.arsc", &[0; 300], 0),
        ],
        true,
        None,
    );
    let (_, central, _) = directory(&overlap).unwrap();
    let size = overlap.len() - signature(&overlap, central).unwrap() - 600;
    for delta in [0, 1] {
        for offset in [18, 22, central + 20, central + 24] {
            overlap[offset..offset + 4].copy_from_slice(&((size + delta) as u32).to_le_bytes());
        }
        if delta == 0 {
            assert_eq!(
                measure(&overlap, Product::Reference, false)
                    .unwrap()
                    .zip_overhead,
                0
            );
        }
        measure_case(&overlap, false, false, true);
    }
    let good = archive(0, 16384, true);
    let (_, cd, _) = directory(&good).unwrap();
    for pos in [cd - 24, cd + 42, cd + 30] {
        let mut bad = good.clone();
        bad[pos..pos + 4].fill(255);
        measure_case(&bad, true, false, true);
    }
    let mut bin = fixtures::elf(16384);
    let plain = |dex: &[u8], lib: &[u8]| {
        zip(
            &[
                ("AndroidManifest.xml", b"x", 0),
                ("classes.dex", dex, 0),
                ("resources.arsc", b"z", 0),
                (LIBRARY, lib, 0),
            ],
            true,
            None,
        )
    };
    measure_case(&plain(b"d", &bin), true, false, true);
    measure_case(&plain(b"", &bin), false, false, true);
    measure_case(
        &zip(
            &[
                ("AndroidManifest.xml", b"x", 0),
                ("classes.dex", b"", 0),
                ("resources.arsc", b"z", 0),
            ],
            true,
            None,
        ),
        false,
        false,
        true,
    );
    bin[96] = 177;
    measure_case(&plain(b"d", &bin), true, false, true);
    bin.truncate(64);
    bin[56] = 0;
    measure_case(&plain(b"d", &bin), true, false, true);
    bin[0] = 0;
    measure_case(&plain(b"d", &bin), true, false, true);
    let opted = archive_with_entries(0, 16384, true, false, &[(ASSET, b"{}")]);
    for bytes in [
        &good,
        &opted,
        &archive(8, 16384, true),
        &archive(0, 4096, true),
        &archive(0, 16384, false),
        &archive_with_descriptor(0, 16384, true, true),
        &archive_with_entries(0, 16384, true, false, &[(PLAN, b"x")]),
        &archive_with_entries(0, 16384, true, false, &[("other", b"x")]),
    ] {
        measure_case(bytes, true, false, true);
    }
    measure_case(&opted, true, true, true);
    measure_case(&good, true, true, true);
    let reference = zip(
        &[
            ("AndroidManifest.xml", b"a", 0),
            ("resources.arsc", b"b", 0),
            ("classes.dex", b"d", 0),
        ],
        true,
        None,
    );
    measure_case(&reference, false, false, true);
    let (end, start, _) = directory(&good).unwrap();
    for pos in [
        0,
        6,
        8,
        14,
        26,
        28,
        30,
        start - 32,
        start - 24,
        start - 16,
        start,
        start + 8,
        start + 10,
        start + 16,
        start + 20,
        start + 24,
        start + 28,
        start + 30,
        start + 32,
        start + 42,
        start + 46,
        end,
        end + 8,
        end + 10,
        end + 12,
        end + 16,
        end + 20,
    ] {
        let mut bad = good.clone();
        bad[pos] ^= 1;
        measure_case(&bad, true, false, true);
    }
    let shader = bundle(b"x");
    for i in [0, 7, 8, 11, 12, 16, 20, 24, 71, 72, 80, 88, 94, 102, 103] {
        game_case(&shader[..i], true);
    }
    for s in [
        &b"EXASBND1\x01abcd"[..],
        b"EXASBND1\x00abcd",
        b"EXASBND1\x01abcx",
        b"EXASBND1\x01abc",
    ] {
        game_case(s, true);
    }
    // One key row whose word block is longer than the rest of the bundle.
    for words in [26u32, 27, 100] {
        let mut b = b"EXGSKEY1".to_vec();
        for v in [1u32, 0, words] {
            b.extend(v.to_le_bytes());
        }
        b.extend([0u8; 40]);
        b.extend(std::iter::repeat(0x11).take(words as usize * 4));
        b.extend(b"EXVKMNF1");
        b.extend(1u64.to_le_bytes());
        b.push(b'a');
        b.extend(1u64.to_le_bytes());
        b.push(0);
        game_case(&b, true);
    }
    let line="V3.0 Signer: certificate SHA-256 digest: ab12\nV3.0 Signer: certificate SHA-1 digest: cd\n";
    for s in [
        "",
        "classes.dex",
        "classes2.dex",
        "classes02.dex",
        "classes1.dex",
        "classes18446744073709551615.dex",
        "classes18446744073709551616.dex",
        "classesx.dex",
        "  com.exact.plant-life\t",
        "org.exact.app",
        ".",
        "a./",
        "a.b_",
        line,
        "Signer certificate SHA-256 digest: a\nSigner certificate SHA-256 digest: b",
        "Signer certificate SHA-256 digest: a\nSigner certificate SHA-256 digest: a",
    ] {
        text_case(s, true)
    }
    for path in [
        "a.png",
        "a.jpg",
        "a.jpeg",
        "a.webp",
        "a.gif",
        "a.bmp",
        "a.heic",
        "a.HeIF",
        "x/y.mp4",
        "y.M4V",
        "x.TTF",
        "x.otf",
        ".x.png",
        "../bad.mp4",
        "x//y.jpg",
        "x/../a.ttf",
        "a\\b.otf",
        "a/b",
        "/x.jpg",
        "",
    ] {
        text_case(&format!("assets/app_assets/{path}"), true)
    }
    args_case(&[], true);
    for args in [
        &["x"][..], &["x", "--expect-world", "w"], &["x", "--no-world", "--expect-world", "w"],
        &["x", "--expect-world", "w", "--no-world"], &["x", "--package", "p", "--package", "q"],
        &["x", "--app-dir", "d", "--unknown"], &["x", "--allow-cleartext", "--expect-dynamic-colours", "--bogus"],
        &["x", "--expect-world", "\u{e9}"], &["x", "--package", "a.b", "--expect-world", "w", "--app-dir", "d"],
        &["x", "--unstripped-android", "a", "--unstripped-surface", "b", "--expect-native-views"],
    ] {
        args_case(args, true);
    }
    for flag in [
        "--app-dir",
        "--package",
        "--expect-world",
        "--unstripped-android",
        "--unstripped-surface",
        "--no-world",
        "--expect-native-views",
        "--no-native-views",
        "--unknown",
    ] {
        args_case(&["x", flag], true)
    }
    for flags in [
        ["--expect-native-views", "--no-native-views"],
        ["--no-native-views", "--expect-native-views"],
    ] {
        args_case(&["x", flags[0], flags[1]], true)
    }
    args_case(
        &[
            "x",
            "--app-dir",
            "dir",
            "--unstripped-android",
            "a",
            "--unstripped-surface",
            "b",
            "--package",
            "p",
            "--no-world",
            "--expect-world",
            "garden",
            "--expect-dynamic-colours",
            "--allow-cleartext",
            "--expect-native-views",
        ],
        true,
    );
    args_case(
        &[
            "x",
            "--expect-world",
            "garden",
            "--no-world",
            "--package",
            "p",
            "--package",
            "q",
        ],
        true,
    );
    let mut state = 141u64;
    let mut bytes = good.clone();
    let mut total = 0;
    for i in 0..1000000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let k = (state >> 32) as usize;
        let index = k % good.len();
        bytes[index] ^= (state >> 16) as u8;
        measure_case(&bytes, true, false, false);
        bytes[index] = good[index];
        let mut changed = shader.clone();
        let j = k % shader.len();
        changed[j] ^= (state >> 16) as u8;
        game_case(&changed, false);
        text_case(
            &match i % 4 {
                0 => format!("classes{k}.dex"),
                1 => format!(
                    "assets/app_assets/{k}/x.{}",
                    ["png", "otf", "m4v", "txt"][k % 4]
                ),
                2 => format!(" \u{3000}foo.{k}-x "),
                _ => format!("Signer certificate SHA-256 digest: {k}\n"),
            },
            false,
        );
        total += 1;
    }
    eprintln!("COUNT apk {total}");
    eprintln!("COUNT shader_bundle {total}");
    eprintln!("COUNT asset_bundle {total}");
    eprintln!("COUNT signer {total}");
    eprintln!("COUNT text {total}");
}

fn vector_cases() {
    let mut count = 0;
    let mut seed = 7u64;
    for words in [
        vec![],
        vec![0u32],
        vec![1],
        vec![1, 1, 0],
        vec![1, 1, 0, 2],
        vec![1, 999, 6, 0],
        vec![1, 1, u32::MAX, 8],
        vec![1, 1, 4, 7, 0],
        vec![2, 1, 4, 0, 1, 0, 1],
        vec![2, 1, 4, 0, 1, 0, 2],
        vec![2, 0, 4, 17, u32::MAX, 0, 0],
        vec![3, 1, 4, 0, 2, 0, 1, 3, 0, 2],
        vec![4, 0, 4, 17, 3, 0, 0, 6, 0, 3, 9, 0, 6],
    ] {
        let bytes: Vec<_> = words.iter().flat_map(|n| n.to_le_bytes()).collect();
        for len in 0..=bytes.len() {
            let s = &bytes[..len];
            let result = validate_vectors_bin(s);
            assert_eq!(result, adapted::validate_vectors_bin(s));
            if len != bytes.len() && len != bytes.len().saturating_sub(1) {
                continue;
            }
            let status = match result {
                Ok(()) => 0,
                Err(e) if e.contains("zero records") => 2,
                Err(e) if e.contains("alias is truncated") => 3,
                Err(e) if e.contains("unresolved") => 4,
                Err(e) if e.contains("record is truncated") => 5,
                Err(e) if e.contains("duplicate") => 6,
                Err(e) if e.contains("trailing") => 7,
                Err(e) if e.ends_with("is truncated") => 1,
                _ => unreachable!(),
            };
            emit("vector",s,format!("var slots: FixedArray[u32,8]=fixed_new()|var d: FixedArray[u32,2]=fixed_new()|return at_vectors(bytes: s,edit slots: slots.as_mut_slice(),edit detail: d.as_mut_slice())=={status}"))
        }
        if bytes.is_empty() {
            continue;
        }
        for _ in 0..83334 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mut s = bytes.clone();
            s[(seed >> 32) as usize % bytes.len()] ^= seed as u8;
            assert_eq!(
                validate_vectors_bin(&s),
                adapted::validate_vectors_bin(&s),
                "{s:?}"
            );
            count += 1;
        }
    }
    eprintln!("COUNT vectors {count}");
}
