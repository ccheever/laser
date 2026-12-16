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
                        let file = match e[1].as_str() {
                            Some("") => dir.clone(),
                            Some(name) => dir.join(name),
                            None => root.join("app.json"),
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
                        let mut files = json!({});
                        for p in entries {
                            files[p.file_name().unwrap().to_string_lossy().as_ref()] = Value::Null;
                        }
                        capture["files"] = files;
                    }
                    Err(e) => {
                        capture["files"] = json!(e.to_string());
                        capture["missing"] = json!(e.kind() == std::io::ErrorKind::NotFound);
                    }
                }
            }
            Value::String(name) => {
                assert_eq!(capture["files"][&name], Value::Null);
                let data = crate::workspace_policy::read_app_bytes(
                    policy.as_deref_mut(),
                    root,
                    &dir.join(&name),
                );
                capture["files"][&name] = match data {
                    Err(e) => json!({"error":e.to_string()}),
                    Ok(bytes) => match String::from_utf8(bytes) {
                        Ok(s) => Value::String(s),
                        Err(e) => {
                            json!({"hex":e.as_bytes().iter().map(|b|format!("{b:02x}")).collect::<String>()})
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
