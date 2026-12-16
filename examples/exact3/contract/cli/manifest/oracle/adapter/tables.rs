// The workspace keeps its policy and executes one requested IO operation
// at a time. Directory completions and file bytes live until publication.
fn cli_mf_load(
    root: &Path,
    manifest: &Manifest,
    mut policy: Option<&mut crate::workspace_policy::ActivePolicy>,
) -> Result<Option<Arc<Strings>>, Vec<CompileError>> {
    use serde_json::{Value, json};
    let mut capture = json!({});
    if let Some(base) = manifest.json.pointer("/strings/base") {
        capture["base"] = base.clone();
    }
    let mut paths: Vec<std::path::PathBuf> = Vec::new();
    let mut dir = std::path::PathBuf::new();
    loop {
        let reply = match crate::manifest::bridge::call(31, &capture) {
            Ok(reply) => reply,
            Err(wire) => {
                let errors: Value = serde_json::from_str(&wire).unwrap();
                return Err(errors
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|e| {
                        let file = if let Some(i) = e[1].as_u64() {
                            paths[i as usize].clone()
                        } else {
                            match e[1].as_str() {
                                Some("") => dir.clone(),
                                Some(name) => dir.join(name),
                                None => root.join("app.json"),
                            }
                        };
                        CompileError {
                            pass: "strings",
                            id: e[0].as_str().unwrap().to_owned(),
                            message: e[2].as_str().unwrap().to_owned(),
                            span: Span::default(),
                            file: Some(file.into()),
                            related: Box::new([]),
                        }
                    })
                    .collect());
            }
        };
        match reply {
            Value::Null => return Ok(None),
            Value::String(name) if capture.get("files").is_none() => {
                dir = root.join(name);
                let listed = if policy.is_some() {
                    dir.to_str()
                        .ok_or_else(|| exact_filesystem::refuse("source path must be UTF-8"))
                        .and_then(|path| exact_filesystem::Directory::root(path, false))
                        .and_then(|folder| folder.names())
                        .map(|names| {
                            names
                                .into_iter()
                                .map(|name| dir.join(name))
                                .collect::<Vec<_>>()
                        })
                } else {
                    std::fs::read_dir(&dir)
                        .map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect())
                };
                match listed {
                    Ok(entries) => {
                        let mut data = Vec::new();
                        let mut ends = Vec::new();
                        for path in &entries {
                            data.extend_from_slice(path.file_name().unwrap().as_encoded_bytes());
                            ends.push(u32::try_from(data.len()).unwrap());
                        }
                        let mut order = vec![0; ends.len()];
                        let mut tmp = vec![0; ends.len()];
                        let n = manifest_k::directory::cli_manifest_directory(
                            &data, &ends, &mut order, &mut tmp,
                        )
                        .unwrap();
                        let mut files = Vec::new();
                        for id in &order[..usize::try_from(n).unwrap()] {
                            let path = &entries[*id as usize];
                            let raw = path.file_name().unwrap().as_encoded_bytes();
                            let mut display =
                                vec![0; raw.len().saturating_mul(3).min(u32::MAX as usize)];
                            let size =
                                manifest_k::publication::cli_manifest_display(raw, &mut display)
                                    .unwrap();
                            let label =
                                std::str::from_utf8(&display[..usize::try_from(size).unwrap()])
                                    .unwrap();
                            files.push(json!([label, null]));
                            paths.push(path.clone());
                        }
                        capture["files"] = Value::Array(files);
                    }
                    Err(e) => {
                        capture["files"] = json!(e.to_string());
                        capture["missing"] = json!(e.kind() == std::io::ErrorKind::NotFound);
                    }
                }
            }
            Value::Number(index) => {
                let slot = index.as_u64().unwrap() as usize;
                assert_eq!(capture["files"][slot][1], Value::Null);
                let data = crate::workspace_policy::read_app_bytes(
                    policy.as_deref_mut(),
                    root,
                    &paths[slot],
                );
                capture["files"][slot][1] = match data {
                    Err(e) => json!({"error":e.to_string()}),
                    Ok(bytes) => match String::from_utf8(bytes) {
                        Ok(s) => Value::String(s),
                        Err(e) => {
                            let raw = e.as_bytes();
                            let mut hex =
                                vec![0; raw.len().saturating_mul(2).min(u32::MAX as usize)];
                            let n = manifest_k::codec::base_hex(raw, &mut hex).unwrap();
                            assert_eq!(usize::try_from(n).unwrap(), hex.len());
                            json!({"hex":String::from_utf8(hex).unwrap()})
                        }
                    },
                };
            }
            Value::Array(values) => {
                let tables = values[1]
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(name, table)| {
                        (
                            name.clone(),
                            table
                                .as_object()
                                .unwrap()
                                .iter()
                                .map(|(key, value)| {
                                    (key.clone(), value.as_str().unwrap().to_owned())
                                })
                                .collect(),
                        )
                    })
                    .collect();
                return Ok(Some(Arc::new(Strings {
                    base: values[0].as_str().unwrap().to_owned(),
                    tables,
                })));
            }
            _ => panic!("invalid table reply"),
        }
    }
}
