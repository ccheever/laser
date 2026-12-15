pub(crate) fn directory_in_range(
    bytes: &[u8],
    min: usize,
    max: usize,
) -> Option<(usize, usize, usize)> {
    let mut row = [0; 3];
    crate::ffi::at_directory(bytes, min.try_into().ok()?, max.try_into().ok()?, &mut row)
        .unwrap()
        .then_some((row[0] as usize, row[1] as usize, row[2] as usize))
}
pub(crate) fn signature(bytes: &[u8], directory: usize) -> Option<usize> {
    let n = crate::ffi::at_signature(bytes, directory.try_into().ok()?).unwrap();
    std::num::NonZeroU32::new(n).map(|v| v.get() as usize)
}
pub(crate) fn entry<'a>(
    bytes: &'a [u8],
    payload_end: usize,
    central: &'a [u8],
) -> Option<(Entry<'a>, usize)> {
    let mut row = [0; 6];
    if !crate::ffi::at_entry(bytes, payload_end.try_into().ok()?, central, &mut row).unwrap() {
        return None;
    }
    let [name, method, uncompressed_len, start, size, next] = row.map(|x| x as usize);
    Some((
        Entry {
            name: std::str::from_utf8(&central[46..46 + name]).unwrap(),
            method: method as u16,
            uncompressed_len,
            data: &bytes[start..start + size],
        },
        next,
    ))
}
fn elf_result(code: u32) -> Result<()> {
    match code {
        0=>Ok(()),
        1=>Err("native library must be an ELF64 AArch64 shared object; rebuild with NDK clang".into()),
        2=>Err("native library has no PT_LOAD segments; rebuild the shared object".into()),
        n=>Err(format!("PT_LOAD #{} has invalid bounds or 16 KiB alignment; relink with -Wl,-z,max-page-size={PAGE}",n-3)),
    }
}
pub(crate) fn elf(bytes: &[u8]) -> Result<()> {
    elf_result(crate::ffi::at_elf(bytes).unwrap())
}
fn measure(bytes: &[u8], product: Product, delivery: bool) -> Result<Sizes> {
    let mut sizes = [0; 7];
    let mut error = [0; 2];
    let code = crate::ffi::at_measure(
        bytes,
        matches!(product, Product::Hello),
        delivery,
        &mut sizes,
        &mut error,
    )
    .unwrap();
    let [apk, library, dex, resources, plan, signature, zip_overhead] = sizes;
    let name =
        || std::str::from_utf8(&bytes[error[0] as usize..(error[0] + error[1]) as usize]).unwrap();
    match code {
        0 => Ok(Sizes {
            apk,
            library,
            dex,
            resources,
            plan,
            signature,
            zip_overhead,
        }),
        1 => Err("APK ZIP directory is malformed; rebuild the APK".into()),
        2 => Err(
            "APK signature block is missing or malformed; sign the aligned APK with apksigner"
                .into(),
        ),
        3 => Err("APK ZIP data descriptors are unsupported; rebuild with the SDK pipeline".into()),
        4 => Err(format!("duplicate APK entry {}; rebuild the APK", name())),
        5 => Err("native library must be stored; pack it with zip -0".into()),
        6 => Err(format!(
            "unexpected APK entry {}; rebuild the product package",
            name()
        )),
        7 => Err("APK entries are missing; rebuild the product package".into()),
        n => Err(elf_result(n - 8).unwrap_err()),
    }
}
