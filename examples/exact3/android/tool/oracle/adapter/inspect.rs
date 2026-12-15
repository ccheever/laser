pub(crate) fn verify_apk(
    sdk: &Sdk,
    signed: &Path,
    product: Product,
    ceiling: Sizes,
    delivery: bool,
) -> Result<Sizes> {
    let read = fs::read(signed).map_err(|error| format!("read signed APK: {error}"));
    let op = crate::ffi::at_verify_next(1, read.is_ok()).unwrap();
    match op {
        2 => verify(&read?, product, ceiling, delivery, || inspect(sdk, signed)),
        17 => Err(read.unwrap_err()),
        _ => unreachable!(),
    }
}

pub(crate) fn verify(
    bytes: &[u8],
    product: Product,
    ceiling: Sizes,
    delivery: bool,
    inspect: impl FnOnce() -> Result<(String, String)>,
) -> Result<Sizes> {
    let mut request = 2;
    let mut callback = Some(inspect);
    let mut sizes = Sizes::default();
    let mut report = Default::default();
    loop {
        let result = match request {
            0 => return Ok(sizes),
            2 => measure(bytes, product, delivery).map(|value| sizes = value),
            3 => sizes.check(ceiling),
            4 => callback.take().unwrap()().map(|value| report = value),
            5 => badging(&report.0, product),
            6 => native_extraction(&report.1),
            _ => unreachable!(),
        };
        request = crate::ffi::at_verify_next(request, result.is_ok()).unwrap();
        if request >= 16 {
            return Err(result.unwrap_err());
        }
    }
}

pub(crate) fn inspect(sdk: &Sdk, signed: &Path) -> Result<(String, String)> {
    let mut op = 7;
    let mut signature = String::new();
    let mut badge = String::new();
    let mut tree = String::new();
    loop {
        let result = match op {
            0 => return Ok((badge, tree)),
            9 => crate::ffi::at_scheme(signature.as_bytes())
                .unwrap()
                .then_some(String::new())
                .ok_or_else(|| {
                    "APK signature requires v2 or later; sign the aligned APK with apksigner"
                        .to_owned()
                }),
            _ => {
                let mut text = [0; 128];
                let n =
                    usize::try_from(crate::ffi::at_verify_text(op, &mut text).unwrap()).unwrap();
                let mut parts = std::str::from_utf8(&text[..n]).unwrap().split('\0');
                let step = parts.next().unwrap();
                let exe = match op {
                    7 => &sdk.zipalign,
                    8 => &sdk.apksigner,
                    10 | 11 => &sdk.aapt2,
                    _ => unreachable!(),
                };
                run(sdk.command(exe).args(parts).arg(signed), step)
            }
        };
        let next = crate::ffi::at_verify_next(op, result.is_ok()).unwrap();
        if next >= 16 {
            return Err(result.unwrap_err());
        }
        match op {
            8 => signature = result?,
            10 => badge = result?,
            11 => tree = result?,
            _ => (),
        }
        op = next;
    }
}
