pub(crate) fn normalize_package(raw: &str) -> Result<String> {
    let mut out = vec![0; raw.len()];
    let n = crate::ffi::at_package(raw.as_bytes(), &mut out).unwrap();
    if n < 0 {
        return Err(format!("invalid Android package identifier {raw:?}"));
    }
    out.truncate(n as usize);
    Ok(String::from_utf8(out).unwrap())
}
fn dex_entry_index(name: &str) -> Option<usize> {
    std::num::NonZeroU64::new(crate::ffi::at_dex_index(name.as_bytes()).unwrap())
        .map(|v| v.get() as usize)
}
fn is_bundled_image_asset(name: &str) -> bool {
    crate::ffi::at_media(name.as_bytes()).unwrap() == 1
}
fn is_bundled_video_asset(name: &str) -> bool {
    crate::ffi::at_media(name.as_bytes()).unwrap() == 2
}
fn is_bundled_font_asset(name: &str) -> bool {
    crate::ffi::at_media(name.as_bytes()).unwrap() == 3
}
pub fn parse_verify_hybrid_args(
    rest: &[std::ffi::OsString],
    usage: &str,
) -> Result<HybridVerifyOptions> {
    let mut bytes = Vec::new();
    let mut indexes = vec![0];
    for arg in rest {
        bytes.extend_from_slice(arg.as_encoded_bytes());
        indexes.push(
            bytes
                .len()
                .try_into()
                .map_err(|_| "argument buffer exceeds u32")?,
        );
    }
    let mut opts = [0; 10];
    let code = crate::ffi::at_parse_args(&bytes, &indexes, &mut opts).unwrap();
    let arg = |index: u32| index.checked_sub(1).map(|i| &rest[i as usize]);
    match code {
        0 => Ok(HybridVerifyOptions {
            apk: arg(opts[0]).unwrap().into(),
            app_dir: arg(opts[1]).map(Into::into),
            package_override: arg(opts[2]).map(|s| s.to_str().unwrap().to_owned()),
            world_override: (opts[9] != 0)
                .then(|| arg(opts[3]).map(|s| s.to_str().unwrap().to_owned())),
            unstripped_android: arg(opts[4]).map(Into::into),
            unstripped_surface: arg(opts[5]).map(Into::into),
            allow_cleartext: opts[6] != 0,
            expect_dynamic_colours: opts[7] != 0,
            expect_native_views: match opts[8] {
                0 => None,
                v => Some(v == 1),
            },
        }),
        1 => Err(format!("missing APK path for verify-hybrid; {usage}")),
        2 => Err("missing path after --app-dir".into()),
        3 => Err("missing package after --package".into()),
        4 => Err("missing world name after --expect-world".into()),
        5 => Err("missing path after --unstripped-android".into()),
        6 => Err("missing path after --unstripped-surface".into()),
        7 => Err(
            "conflicting verify-hybrid flags: --expect-native-views and --no-native-views".into(),
        ),
        8 => Err(format!(
            "unknown verify-hybrid flag {:?}; {usage}",
            rest[opts[0] as usize].to_str().unwrap_or("")
        )),
        _ => unreachable!(),
    }
}

pub(crate) fn no_naga_symbols(symbols: &str) -> Result<()> {
    match crate::ffi::at_forbidden(symbols.as_bytes(),true).unwrap(){
        0=>Ok(()),
        0x100000000=>Err("surface symbol table is empty; build libexact_surface.so with strip=false before stripping".into()),
        span=>Err(format!("surface library linked forbidden shader translator symbol {}; build with --cfg exact_baked_shaders",&symbols[(span>>32)as usize..span as u32 as usize])),
    }
}
fn check_dynamic_colour_symbols(expect_dynamic_colours: bool, symbols: &str) -> Result<()> {
    match crate::ffi::at_dynamic(symbols.as_bytes(),expect_dynamic_colours).unwrap(){
        0=>Ok(()),
        1=>Err(format!("{HYBRID_LIB} dynamic symbol table contains zero parseable symbols; verify packaged JNI exports")),
        2=>Err(format!("{HYBRID_LIB} is missing exported {DYNAMIC_PALETTE_SYMBOL}; build with --cfg exact_dynamic_colours and JNI version script")),
        3=>Err(format!("{HYBRID_LIB} leaked {DYNAMIC_PALETTE_SYMBOL} into a non-dynamic-colour build (violates P9)")),
        _=>unreachable!()
    }
}
fn validate_vectors_bin(bytes: &[u8]) -> Result<()> {
    let mut slots = vec![0; 1 + 2 * (bytes.len().saturating_sub(4) / 9)];
    let mut detail = [0; 2];
    let status = crate::ffi::at_vectors(bytes, &mut slots, &mut detail).unwrap();
    let [site, alias] = detail;
    Err(match status {
        0 => return Ok(()),
        1 => format!("{HYBRID_VECTORS} is truncated"),
        2 => format!("{HYBRID_VECTORS} has zero records (violates P9)"),
        3 => format!("{HYBRID_VECTORS} alias is truncated"),
        4 => format!("{HYBRID_VECTORS} has unresolved alias {site} -> {alias}"),
        5 => format!("{HYBRID_VECTORS} record is truncated"),
        6 => format!("duplicate site {site} in {HYBRID_VECTORS}"),
        7 => format!("{HYBRID_VECTORS} has trailing bytes"),
        _ => unreachable!(),
    })
}
// The directory checks and the app.json read are OS calls and the parse is
// serde_json; K picks the package, world and min SDK (at_hybrid_expect).
pub(crate) fn resolve_expectations(options: &HybridVerifyOptions) -> Result<HybridExpectation> {
    let mut app_id: Option<String> = None;
    let mut app_read = false;
    if let Some(app_dir) = &options.app_dir {
        if !app_dir.is_dir() {
            return Err(format!(
                "--app-dir {} does not exist or is not a directory",
                app_dir.display()
            ));
        }
        let app_json = app_dir.join("app.json");
        if !matches!(app_json.symlink_metadata(), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
        {
            if !app_json.is_file() {
                return Err(format!(
                    "read {}: expected a regular file",
                    app_json.display()
                ));
            }
            let text = fs::read_to_string(&app_json)
                .map_err(|e| format!("read {}: {e}", app_json.display()))?;
            let value: serde_json::Value = serde_json::from_str(&text)
                .map_err(|e| format!("parse {}: {e}", app_json.display()))?;
            app_id = value
                .get("app")
                .and_then(|a| a.get("id"))
                .and_then(|v| v.as_str())
                .or_else(|| value.get("id").and_then(|v| v.as_str()))
                .map(str::to_owned);
            app_read = true;
        }
    }
    let id = app_id.as_deref().unwrap_or("");
    let over = options.package_override.as_deref().unwrap_or("");
    let explicit = options.world_override.as_ref();
    let mut flags = (options.package_override.is_some() as u32)
        | ((app_id.is_some() as u32) << 1)
        | ((explicit.is_some() as u32) << 2)
        | ((matches!(explicit, Some(Some(_))) as u32) << 3)
        | ((app_read as u32) << 5);
    let mut app_world = None;
    let mut dst = vec![0; 13 + id.len() + over.len()];
    let mut state = [0u64; 4];
    loop {
        match crate::ffi::at_hybrid_expect(flags, id.as_bytes(), over.as_bytes(), &mut dst, &mut state).unwrap() {
            0 => break,
            1 => return Err(format!("invalid Android package identifier {id:?}")),
            2 => return Err(format!("invalid Android package identifier {over:?}")),
            3 => {
                app_world = parse_app_worlds(options.app_dir.as_ref().unwrap())?.map(|spec| spec.stem);
                flags |= (app_world.is_some() as u32) << 4;
            }
            _ => panic!("at_hybrid_expect refused the adapter's buffers"),
        }
    }
    dst.truncate(state[1] as usize);
    Ok(HybridExpectation {
        package: String::from_utf8(dst).unwrap(),
        world: match state[3] {
            0 => None,
            1 => explicit.cloned().flatten(),
            _ => app_world,
        },
        min_sdk: state[2] as u32,
        allow_cleartext: options.allow_cleartext,
    })
}
// The helpers the tests call directly run the K the machines use.
pub(crate) fn map_world_crate(crate_name: &str) -> Result<Option<String>> {
    match crate::ffi::at_world_crate(crate_name.as_bytes()).unwrap() {
        0 => Ok(None),
        span => Ok(Some(crate::world_table::world_stem(&crate_name[(span >> 32) as usize..span as u32 as usize])?)),
    }
}
pub(crate) fn check_surface_world_isolation(expected_world: &str, symbols: &str) -> Result<()> {
    let wdebug = format!("{expected_world:?}");
    let mut state = [0u64; 24];
    let mut text = vec![0; 256 + wdebug.len()];
    match crate::ffi::at_hybrid_isolation(expected_world.as_bytes(), wdebug.as_bytes(), symbols.as_bytes(), &mut state, &mut text).unwrap() {
        0 => Ok(()),
        1 => Err(String::from_utf8(text[..state[17] as usize].to_vec()).unwrap()),
        _ => panic!("at_hybrid_isolation refused the adapter's buffers"),
    }
}
pub(crate) fn check_platform_needed(entry_name: &str, dynamic: &str) -> Result<()> {
    let mut state = [0u64; 24];
    let mut text = vec![0; 128 + entry_name.len() + dynamic.len()];
    match crate::ffi::at_hybrid_needed(entry_name.as_bytes(), dynamic.as_bytes(), &mut state, &mut text).unwrap() {
        0 => Ok(()),
        1 => Err(String::from_utf8(text[..state[17] as usize].to_vec()).unwrap()),
        _ => panic!("at_hybrid_needed refused the adapter's buffers"),
    }
}
pub(crate) fn check_cleartext(tree: &str, allow_cleartext: bool) -> Result<()> {
    // verify::attribute is K (at_attribute); the Debug text is the host's.
    let values = verify::attribute(
        tree,
        "      E: application ",
        "usesCleartextTraffic(0x010104ec)",
    )
    .ok_or("AndroidManifest.xml must declare exactly one <application>; rebuild the manifest")?;
    let mut list = Vec::new();
    for v in &values {
        list.extend_from_slice(&(v.len() as u32).to_le_bytes());
        list.extend_from_slice(v.as_bytes());
    }
    if !crate::ffi::at_hybrid_plain(&list, allow_cleartext).unwrap() {
        return Err(format!(
            "release hybrid APK declares non-false android:usesCleartextTraffic ({values:?}); omit cleartext traffic or pass --allow-cleartext for local dev"
        ));
    }
    Ok(())
}
