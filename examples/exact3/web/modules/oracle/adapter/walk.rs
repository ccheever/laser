fn bundle_app_web_dir(app: &Path, assets: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
    use crate::kw::k;
    let root = app
        .join("modules/web")
        .canonicalize()
        .map_err(|e| format!("Cannot open modules/web: {e}"))?;
    let app_canon = app
        .canonicalize()
        .map_err(|e| format!("Cannot canonicalize app directory: {e}"))?;
    let prefix = root.to_string_lossy();
    if k::web_modules_asset(
        app_canon.to_string_lossy().as_bytes(),
        prefix.as_bytes(),
        1,
        0,
        &mut [],
    )
    .unwrap()
        != -4
    {
        return Err("modules/web escapes the app directory".into());
    }
    let mut paths = vec![root.clone()];
    let mut stack = Vec::new();
    let mut req = k::WebRequest {
        serial: 1,
        epoch: 1,
        handle: 1,
        operation: 1,
        capacity: u32::MAX,
        payload: 0,
    };
    let mut asset = String::new();
    while req.operation != 0 {
        let index = (req.handle - 1) as usize;
        let path = paths[index].clone();
        let base = u32::try_from(paths.len() + 1).unwrap();
        let mut data = Vec::new();
        let mut ends = Vec::new();
        let mut kind = 0;
        let mut read = None;
        let result = (|| -> Result<(), String> {
            match req.operation {
                1 => {
                    for entry in std::fs::read_dir(&path)
                        .map_err(|e| format!("Cannot read {}: {e}", path.display()))?
                    {
                        let entry =
                            entry.map_err(|e| format!("Cannot read directory entry: {e}"))?;
                        data.extend_from_slice(entry.file_name().to_string_lossy().as_bytes());
                        ends.push(data.len().try_into().unwrap());
                        paths.push(entry.path());
                    }
                    stack.resize(paths.len(), 0);
                }
                2 => {
                    let canon = path
                        .canonicalize()
                        .map_err(|e| format!("Cannot resolve {}: {e}", path.display()))?;
                    kind = if canon.is_dir() {
                        1
                    } else if canon.is_file() {
                        2
                    } else {
                        0
                    };
                    data.extend_from_slice(canon.to_string_lossy().as_bytes());
                    paths[index] = canon;
                }
                3 => {
                    read = Some(std::fs::read(&path).map_err(|e| {
                        format!(
                            "Cannot read modules/web/{}: {e}",
                            asset.strip_prefix("exact-app-modules/").unwrap()
                        )
                    })?);
                }
                _ => unreachable!(),
            }
            Ok(())
        })();
        let reply = k::WebCompletion {
            epoch: req.epoch,
            serial: req.serial,
            handle: req.handle,
            payload: req.payload,
            count: ends.len().try_into().unwrap(),
            bytes: read.as_ref().map_or(data.len(), Vec::len) as u64,
            status: result.is_err().into(),
        };
        let mut dst = vec![0; data.len() + 32];
        let n = k::web_modules_walk_assets(
            &mut req,
            &reply,
            false,
            prefix.as_bytes(),
            &data,
            &ends,
            base,
            kind,
            &mut stack,
            &mut dst,
        )
        .unwrap();
        result?;
        if n == -5 {
            return Err(format!(
                "modules/web asset {} escapes modules/web",
                path.display()
            ));
        }
        if n < 0 {
            return Err("modules/web relative path error".into());
        }
        if let Some(bytes) = read {
            crate::kw::publication::publish(assets, 0, &asset, &bytes);
        }
        if n > 0 {
            dst.truncate(n as usize);
            asset = String::from_utf8(dst).unwrap();
        }
    }
    Ok(())
}
