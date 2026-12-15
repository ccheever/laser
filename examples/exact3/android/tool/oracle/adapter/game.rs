pub(crate) fn shader_bundle(name: &str, bytes: &[u8]) -> Result<()> {
    if crate::ffi::at_shader(bytes).unwrap() {
        Ok(())
    } else {
        Err(format!("{name} is not a baked Vulkan bundle (a shader key table, then a Vulkan manifest); rebake it"))
    }
}
pub(crate) fn asset_bundle(name: &str, bytes: &[u8]) -> Result<()> {
    if crate::ffi::at_asset(bytes).unwrap() {
        Ok(())
    } else {
        Err(format!(
            "{name} is not a valid EXASBND1 multi-family asset bundle; rebake it"
        ))
    }
}
pub(crate) fn signer(certificates: &str) -> Result<String> {
    let span = crate::ffi::at_signer(certificates.as_bytes()).unwrap();
    let a = (span >> 32) as usize;
    let b = span as u32 as usize;
    if a > b {
        return Err(format!(
            "the game APK must name one signer certificate; sign it with apksigner: {certificates}"
        ));
    }
    Ok(certificates[a..b].to_owned())
}
pub(crate) fn collect_dex_classes(dex: &[u8], out: &mut HashSet<String>) -> Result<()> {
    let mut info = [0; 5];
    let mut name = vec![0; dex.len()];
    let mut index = 0;
    loop {
        let status = crate::ffi::at_dex(dex, index, &mut name, &mut info).unwrap();
        let [count, len, ..] = info;
        if status != 0 {
            return Err(dex_reason(status, dex, info));
        }
        if count == 0 {
            break;
        }
        let class_name = String::from_utf8(name[..len as usize].to_vec()).unwrap();
        if !out.insert(class_name) {
            return Err(
                "hybrid APK contains duplicate DEX class definitions; rebuild the APK".into(),
            );
        }
        index += 1;
        if index == count {
            break;
        }
    }
    Ok(())
}

fn dex_reason(status: u32, dex: &[u8], info: [u32; 5]) -> String {
    let [_, _, a, b, c] = info;
    if status == 29 {
        return "hybrid APK contains duplicate DEX class definitions; rebuild the APK".into();
    }
    let reason = match status {
        1 => "invalid magic or header shorter than 112 bytes".to_owned(),
        2 => format!(
            "unsupported version {:?}",
            String::from_utf8_lossy(&dex[4..7])
        ),
        3 => format!("header_size {a:#x} != expected {b:#x}"),
        4 => format!("header file_size {a} != actual {} (min {b})", dex.len()),
        5 => format!(
            "unsupported DEX 041 container (container_size={a}, header_offset={b}, file_size={})",
            dex.len()
        ),
        6 => format!("unsupported endian_tag {a:#x}"),
        7..=9 => format!(
            "{} table ({a}..{}) exceeds DEX size {}",
            ["string_ids", "type_ids", "class_defs"][(status - 7) as usize],
            u64::from(a) + u64::from(b) * u64::from(c),
            dex.len()
        ),
        10 => format!("class_def[{a}] class_idx {b} >= type_ids_size {c}"),
        11 => format!("type_id[{a}] descriptor_idx {b} >= string_ids_size {c}"),
        12 => format!("string_data_off {a:#x} out of data bounds"),
        13 => "string_data_off out of bounds".into(),
        14 => "ULEB128 string length overflow".into(),
        15 => "non-canonical overlong ULEB128 string length".into(),
        16 => "string_data missing NUL terminator".into(),
        17 => "invalid 2-byte MUTF-8 sequence".into(),
        18 => "overlong 2-byte MUTF-8 sequence".into(),
        19 => "invalid 3-byte MUTF-8 sequence".into(),
        20 => "overlong 3-byte MUTF-8 sequence".into(),
        21 => "unpaired high surrogate in MUTF-8".into(),
        22 => "unpaired low surrogate in MUTF-8".into(),
        23 => "invalid MUTF-8 leading byte".into(),
        24 => format!("string_data utf16_size {a} != decoded {b}"),
        25 => "invalid class descriptor".into(),
        _ => unreachable!(),
    };
    format!("malformed DEX: {reason}")
}
pub(crate) fn defines_checked(dex: &[u8], class: &str) -> Result<bool> {
    let mut info = [0; 5];
    let mut buffer = vec![0; dex.len()];
    let mut slots = vec![0; dex.len() / 16 + 1];
    match crate::ffi::at_defines(dex, class.as_bytes(), &mut buffer, &mut slots, &mut info).unwrap()
    {
        0 => Ok(true),
        28 => Ok(false),
        status => Err(dex_reason(status, dex, info)),
    }
}
