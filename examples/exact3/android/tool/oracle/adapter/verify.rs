pub(crate) fn directory_in_range(
    bytes: &[u8],
    min: usize,
    max: usize,
) -> Option<(usize, usize, usize)> {
    let mut row = [0; 3];
    let low = min.try_into().ok()?;
    let high = u32::try_from(max).unwrap_or(u32::MAX);
    if bytes.len() > u32::MAX as usize {
        let end = bytes.len() - 22;
        return crate::ffi::at_footer(&bytes[end..], end as u64, low, high, &mut row)
            .ok()?
            .then_some((end, row[1] as usize, row[2] as usize));
    }
    crate::ffi::at_directory(bytes, low, high, &mut row)
        .ok()?
        .then_some((row[0] as usize, row[1] as usize, row[2] as usize))
}
pub(crate) fn signature(bytes: &[u8], directory: usize) -> Option<usize> {
    if let Ok(at) = u32::try_from(directory) {
        let n = crate::ffi::at_signature(bytes.get(..directory)?, at).ok()?;
        return std::num::NonZeroU32::new(n).map(|v| v.get() as usize);
    }
    // A directory at 2^32 or beyond: K reads the footer, then the head at the
    // start it computed.
    let footer = bytes.get(directory - 24..directory)?;
    let len = crate::ffi::at_signature_footer(footer, directory as u64).ok()?;
    if len == 0 {
        return None;
    }
    let start = directory - len as usize;
    crate::ffi::at_signature_head(bytes.get(start..start + 8)?, len)
        .ok()?
        .then_some(len as usize)
}
pub(crate) fn entry<'a>(
    bytes: &'a [u8],
    payload_end: usize,
    central: &'a [u8],
) -> Option<(Entry<'a>, usize)> {
    let mut row = [0; 6];
    let bytes = bytes.get(..payload_end)?;
    let central = &central[..central.len().min(u32::MAX as usize)];
    let data = if let Ok(limit) = u32::try_from(payload_end) {
        if !crate::ffi::at_entry(bytes, limit, central, &mut row).ok()? {
            return None;
        }
        bytes
    } else {
        // A payload end at 2^32 or beyond: K takes the bytes from the entry's
        // offset (a ZIP32 word) and their full count, and needs only the
        // header, name and extra field inside the loan.
        let pos = usize::try_from(crate::ffi::at_entry_offset(central).ok()?).ok()?;
        let local = bytes.get(pos..)?;
        let window = &local[..local.len().min(u32::MAX as usize)];
        if !crate::ffi::at_entry_local(window, local.len() as u64, central, &mut row).ok()? {
            return None;
        }
        local
    };
    let [name, method, uncompressed_len, start, size, next] = row.map(|x| x as usize);
    Some((
        Entry {
            name: std::str::from_utf8(&central[46..46 + name]).unwrap(),
            method: method as u16,
            uncompressed_len,
            data: &data[start..start + size],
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
    let hello = matches!(product, Product::Hello);
    let (code, names) = if bytes.len() > u32::MAX as usize {
        match directory_in_range(bytes, 3, 6) {
            None => (1, bytes),
            Some((end, start, count)) => {
                let table = &bytes[start..end];
                (
                    crate::ffi::at_measure_parts(
                        &bytes[..start],
                        table,
                        count as u32,
                        hello,
                        delivery,
                        &mut sizes,
                        &mut error,
                    )
                    .unwrap(),
                    table,
                )
            }
        }
    } else {
        (
            crate::ffi::at_measure(bytes, hello, delivery, &mut sizes, &mut error).unwrap(),
            bytes,
        )
    };
    let [apk, library, dex, resources, plan, signature, zip_overhead] = sizes;
    let name =
        || std::str::from_utf8(&names[error[0] as usize..(error[0] + error[1]) as usize]).unwrap();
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

pub(crate) fn attribute<'a>(tree: &'a str, element: &str, name: &str) -> Option<Vec<&'a str>> {
    // Every value line is at least 50 bytes long. Start small and grow on
    // K's capacity refusal (-2) up to the u32 slice limit, so text just
    // under 2^32 bytes needs no 2^32-entry buffer.
    let mut spans = vec![0; 16];
    let n = loop {
        let n = crate::ffi::at_attribute(tree.as_bytes(), element.as_bytes(), name.as_bytes(), &mut spans)
            .unwrap();
        let next = (spans.len() * 2).min(u32::MAX as usize);
        if n != -2 || next == spans.len() {
            break n;
        }
        spans.resize(next, 0);
    };
    if n < 0 {
        return None;
    }
    Some(
        spans[..n as usize]
            .iter()
            .map(|p| &tree[(p >> 32) as usize..*p as u32 as usize])
            .collect(),
    )
}
pub(crate) fn launchable(
    output: &str,
    package: &str,
    min: u32,
    target: u32,
    activity: &str,
) -> Result<()> {
    let status = crate::ffi::at_launch(
        output.as_bytes(),
        package.as_bytes(),
        activity.as_bytes(),
        min,
        target,
    )
    .unwrap();
    launch_error(status, package, min, target, activity)
}

fn launch_error(status: u32, package: &str, min: u32, target: u32, activity: &str) -> Result<()> {
    let (name, value) = match status {
        0 => return Ok(()),
        1 => ("package", package.to_string()),
        2 => ("minSdk", min.to_string()),
        3 => ("targetSdk", target.to_string()),
        4 => ("launchable Activity", activity.to_string()),
        5 => return Err("release APK is debuggable; rebuild the release manifest".into()),
        _ => unreachable!(),
    };
    Err(format!("{name} must be {value}; rebuild the manifest"))
}
pub(crate) fn no_driver(symbols: &str) -> Result<()> {
    match crate::ffi::at_forbidden(symbols.as_bytes(), false).unwrap() {
        0 => Ok(()),
        0x100000000 => {
            Err("native symbol table is empty; inspect the release library before stripping".into())
        }
        span => Err(format!(
            "development or agent driver symbol {}; link only the release session",
            &symbols[(span >> 32) as usize..span as u32 as usize]
        )),
    }
}

pub(crate) fn exports(symbols: &str, delivery: bool) -> Result<()> {
    if crate::ffi::at_exports(symbols.as_bytes(), delivery).unwrap() {
        return Ok(());
    }
    let mut spans = vec![0; symbols.len() / 2 + 1];
    let n = usize::try_from(crate::ffi::at_export_list(symbols.as_bytes(), &mut spans).unwrap())
        .unwrap();
    let actual: Vec<_> = spans[..n]
        .iter()
        .map(|&s| &symbols[(s >> 32) as usize..s as u32 as usize])
        .collect();
    let mut names = [0; 4096];
    let m = usize::try_from(crate::ffi::at_export_names(delivery, &mut names).unwrap()).unwrap();
    let expected: Vec<_> = std::str::from_utf8(&names[..m])
        .unwrap()
        .split('\0')
        .collect();
    Err(format!(
        "unexpected release exports {actual:?}; expected only {expected:?}"
    ))
}

pub(crate) fn native_extraction(tree: &str) -> Result<()> {
    if crate::ffi::at_extract_ok(tree.as_bytes()).unwrap() {
        return Ok(());
    }
    Err(
        "android:extractNativeLibs must be explicitly false on application; rebuild the manifest"
            .into(),
    )
}

pub(crate) fn half(bytes: &[u8], at: usize) -> u16 {
    crate::ffi::at_read_half(&bytes[at..at + 2], 0)
        .unwrap()
        .try_into()
        .unwrap()
}
