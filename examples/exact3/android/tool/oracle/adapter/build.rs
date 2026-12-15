    let hello = matches!(product, Product::Hello);
    let step = |completed, ok| {
        crate::ffi::at_build_step(hello, delivery.is_some(), completed, ok).unwrap()
    };
    let mut request = step(0, true);
    let mut workspace = None;
    let mut out = None;
    let mut sdk = None;
    let mut stage = None;
    let mut signed = None;
    let mut sizes = None;
    let mut link = Some(link);
    let mut files = Vec::new();
    loop {
        if request == 0 {
            return Ok(sizes.unwrap());
        }
        let result = (|| -> Result<()> {
            match request {
                1 => workspace = Some(crate::workspace()?),
                2 => out = Some(output_directory(workspace.as_deref().unwrap(), directory)?),
                3 => sdk = Some(Sdk::resolve(workspace.as_deref().unwrap(), hello)?),
                4 => io(
                    fs::create_dir_all(out.as_ref().unwrap()),
                    "create APK build directory",
                )?,
                5 => {
                    stage = Some(io(
                        tempfile::tempdir_in(out.as_ref().unwrap()),
                        "create APK staging directory",
                    )?)
                }
                6 => {
                    let java: Vec<_> = delivery.iter().map(|x| x.java.clone()).collect();
                    compile_activity(
                        sdk.as_ref().unwrap(),
                        stage.as_ref().unwrap().path(),
                        product,
                        &java,
                        &modules,
                    )?;
                    files.push("classes.dex");
                }
                7 => {
                    prepare_hello(
                        workspace.as_deref().unwrap(),
                        sdk.as_ref().unwrap(),
                        stage.as_ref().unwrap().path(),
                        app,
                        delivery.is_some(),
                        link.take().unwrap(),
                    )?;
                    files.extend([LIBRARY, PLAN]);
                }
                8 => {
                    io(
                        fs::write(
                            stage.as_ref().unwrap().path().join(delivery::ASSET),
                            &delivery.as_ref().unwrap().bootstrap,
                        ),
                        "store the validated delivery bootstrap",
                    )?;
                    files.push(delivery::ASSET);
                }
                9 => {
                    signed = Some(sign(
                        sdk.as_ref().unwrap(),
                        stage.as_ref().unwrap().path(),
                        &files,
                    )?)
                }
                10 => {
                    sizes = Some(verify::verify_apk(
                        sdk.as_ref().unwrap(),
                        signed.as_ref().unwrap(),
                        product,
                        ceiling,
                        delivery.is_some(),
                    )?)
                }
                11 => io(
                    fs::rename(
                        signed.as_ref().unwrap(),
                        out.as_ref().unwrap().join(product.apk_name()),
                    ),
                    "publish verified APK",
                )?,
                _ => unreachable!(),
            }
            Ok(())
        })();
        let next = step(request, result.is_ok());
        if next == request + 16 {
            return Err(result.unwrap_err());
        }
        request = next;
    }
