#[cfg(not(adapted))]
include!("removal_input.rs");
use exact_session::edit::compile_refusal;
use exact_session_host::selection::SourceIdentity;
include!("location_types.rs");
#[cfg(not(adapted))]
include!("stock_locate.rs");
#[cfg(adapted)]
include!("locate_adapter.rs");

fn location_case(text: &str, id: &str, property: &str, next: &str, variant: &str) {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().canonicalize().unwrap();
    let entry = app.join("app.contract");
    let file = "app.contract".to_owned();
    let mut overlays = vec![];
    if variant == "invalid" {
        std::fs::write(&entry, [255]).unwrap();
    } else if variant == "overlay" {
        std::fs::write(&entry, "bad").unwrap();
        overlays.push((entry.clone(), text.to_owned()));
    } else {
        std::fs::write(&entry, text).unwrap();
    }
    let mut mapped = None;
    let mut physical = None;
    let mut current_revision = None;
    let mut source = None;
    let mut caller = None;
    let mut target = StyleTarget::from(id);
    let mut revision = None;
    if matches!(
        variant,
        "held" | "revision" | "moved" | "missing" | "spelling"
    ) {
        let graph = Sources::read(&app).unwrap();
        let start = if variant == "moved" {
            1
        } else {
            text.find("text ").unwrap() as u32
        };
        let name = if variant == "missing" {
            "other.contract".into()
        } else {
            file.clone()
        };
        source = Some(Place {
            file: name,
            start,
            end: start + 4,
        });
        current_revision = graph.file_revision(&file).map(str::to_owned);
        revision = match variant {
            "missing" => None,
            "revision" => Some("outdated".into()),
            _ => Some(graph.file_revision(&file).unwrap().to_owned()),
        };
        if variant == "spelling" {
            target.expect = Some("stale")
        }
    }
    if variant.starts_with("mounted") {
        let graph = Sources::read(&app).unwrap();
        let (plan, map) = contract::compile_path_mapped(&entry).unwrap();
        let views = UseViews::new(&plan);
        let view = views
            .nodes()
            .find(|v| v.use_id.is_some() && v.test_id().as_deref() == Some(id))
            .unwrap();
        let index = view.node.0 as usize;
        let call = view.use_id.unwrap();
        target.component = Some((index, call));
        let at = |(_, (a, b)): (&Path, (Span, Span))| {
            let r = byte_range(text, a, b);
            Place {
                file: file.clone(),
                start: r.start as u32,
                end: r.end as u32,
            }
        };
        let mut declaration = at(map.node(index).unwrap());
        let mut use_at = at(map.component_use(call).unwrap());
        let current = graph.file_revision(&file).unwrap().to_owned();
        mapped = Some(declaration.clone());
        physical = Some(use_at.clone());
        current_revision = Some(current.clone());
        if variant == "mounted-node" || variant == "mounted-both" {
            declaration.end += 1
        }
        if variant == "mounted-call" || variant == "mounted-both" {
            use_at.start += 1
        }
        if variant == "mounted-file" {
            use_at.file = "other.contract".into()
        }
        source = Some(declaration);
        revision = Some(current.clone());
        caller = Some(SourceIdentity {
            place: use_at,
            revision: if variant == "mounted-revision" {
                "outdated".into()
            } else {
                current
            },
            slice: None,
        });
    }
    target.place = source.as_ref();
    target.revision = revision.as_deref();
    target.call = caller.as_ref();
    let span = |r: &Place| serde_json::json!([r.file, r.start, r.end]);
    let resolution = source.as_ref().and_then(|held| {
        let file = contract_syntax::parse(text).ok()?;
        let head = declaration_at(text, &file, held)?;
        Some(edit_span_words(head))
    });
    let property_rows = if matches!(variant, "plain" | "written" | "overlay") {
        let f = contract_syntax::parse(text).unwrap();
        let rows = EditRemoval::new(&f);
        let at = test_ids(&f).next().unwrap().0;
        Some(serde_json::json!([
            rows.nodes,
            rows.attrs,
            rows.names,
            edit_span_words(at)
        ]))
    } else {
        None
    };
    let input = serde_json::json!([
        variant,
        text,
        id,
        property,
        next,
        source.as_ref().map(span),
        caller.as_ref().map(|c| span(&c.place)),
        target.expect,
        revision,
        current_revision,
        caller.as_ref().map(|c| &c.revision),
        mapped.as_ref().map(span),
        physical.as_ref().map(span),
        resolution,
        property_rows
    ]);
    let answer = match locate_in_with(&app, target, property, next, &overlays, None, None) {
        Ok(edit) => {
            let at = edit.declaration.as_ref().map(|place| {
                let parsed = contract_syntax::parse(&edit.before).unwrap();
                let head = declaration_at(&edit.before, &parsed, place).unwrap();
                (
                    edit_span_words(head),
                    parsed
                        .names
                        .extents
                        .get(&head)
                        .copied()
                        .map(edit_span_words),
                )
            });
            println!(
                "{}",
                serde_json::json!([
                    "publish",
                    edit.before,
                    edit.after,
                    edit.cut.start,
                    edit.cut.end,
                    at,
                    edit.argument_replacement,
                    edit.declaration.as_ref().map(span)
                ])
            );
            serde_json::json!([
                1,
                edit.path.strip_prefix(&app).unwrap(),
                edit.before,
                edit.after,
                edit.diff,
                edit_span_words(edit.at),
                edit.cut.start,
                edit.cut.end,
                edit.argument_replacement,
                edit.declaration.as_ref().map(span),
                edit.entry.strip_prefix(&app).unwrap(),
                edit.overlays.len()
            ])
        }
        Err(why) => {
            let diag = why.diagnostic();
            serde_json::json!([
                2,
                why.message().replace(app.to_str().unwrap(), "<app>"),
                diag.id,
                diag.range.as_ref().map(|r| [r.start, r.end])
            ])
        }
    };
    println!("{}", serde_json::json!(["locate", input, answer]));
}

fn opening_cases() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let root = base.join("root");
    std::fs::create_dir(&root).unwrap();
    let text = "component App\n  view\n    text \"A\" testId=\"x\"\n";
    let entry = root.join("app.contract");
    std::fs::write(&entry, text).unwrap();
    let alias = base.join("link");
    std::os::unix::fs::symlink(&root, &alias).unwrap();
    let norm = |p: &Path| {
        p.strip_prefix(&base)
            .unwrap()
            .as_os_str()
            .as_bytes()
            .to_vec()
    };
    for (app, paths) in [
        (base.join("missing"), vec![]),
        (
            base.join(OsStr::from_bytes(b"bad-\xff")),
            vec![entry.clone()],
        ),
        (entry.clone(), vec![]),
        (root.clone(), vec![]),
        (alias.clone(), vec![alias.join("app.contract")]),
        (root.clone(), vec![root.join("unused.contract")]),
        (
            alias.clone(),
            vec![
                alias.join("unused.contract"),
                alias.join("app.contract"),
                root.join("extra.contract"),
            ],
        ),
    ] {
        let root_reply = app.canonicalize();
        let resolved = root_reply.as_ref().ok().map(|p| norm(p));
        let error = root_reply.err().map(|e| e.to_string());
        let keys = paths
            .iter()
            .map(|p| (norm(p), p.canonicalize().ok().map(|v| norm(&v))))
            .collect::<Vec<_>>();
        let overlays = paths
            .into_iter()
            .map(|p| (p, text.to_owned()))
            .collect::<Vec<_>>();
        let result = match locate_in_with(&app, "x".into(), "opacity", "0.5", &overlays, None, None)
        {
            Ok(edit) => serde_json::json!([
                true,
                norm(&edit.entry),
                edit.overlays
                    .iter()
                    .map(|(p, _)| norm(p))
                    .collect::<Vec<_>>()
            ]),
            Err(why) => serde_json::json!([
                false,
                why.message().replace(&format!("{}/", base.display()), ""),
                why.diagnostic().id
            ]),
        };
        println!(
            "{}",
            serde_json::json!(["open", norm(&app), resolved, error, keys, result])
        );
    }
}

fn before_cases(text: &str) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let entry = root.join("app.contract");
    let other = root.join("badge.contract");
    let design = root.join("app.forma");
    let good = "forma palette\ntheme\n  ink = #aabbcc\n";
    std::fs::write(&design, good).unwrap();
    for split in [false, true] {
        if split {
            let (app, badge) = text.split_once("component Badge").unwrap();
            std::fs::write(
                &entry,
                format!("use Badge from \"./badge.contract\"\n{app}"),
            )
            .unwrap();
            std::fs::write(&other, format!("component Badge{badge}")).unwrap();
        } else {
            std::fs::write(&entry, text).unwrap();
        }
        let graph = Sources::read(&root).unwrap();
        let count = graph.contracts().count();
        for overlay in [None, Some(good), Some("forma broken\ntheme\n  ink =\n")] {
            let at = overlay.map(|value| (design.as_path(), value));
            let result = match locate_in_with(&root, "b".into(), "opacity", "0.75", &[], at, None) {
                Ok(edit) => serde_json::json!([
                    true,
                    edit.path.strip_prefix(&root).unwrap(),
                    edit.after,
                    edit.argument_replacement
                ]),
                Err(why) => serde_json::json!([
                    false,
                    why.message().replace(root.to_str().unwrap(), "<app>"),
                    why.diagnostic().id
                ]),
            };
            println!(
                "{}",
                serde_json::json!(["before", text, count, overlay, result])
            );
        }
    }
}

fn outside_cases() {
    for test_id in ["id", "\"quoted\"", "日本語", "x\ny"] {
        let file = "shared/widget.contract";
        let head = Span::point(12, 3);
        #[cfg(not(adapted))]
        let msg = {
            let app = PathBuf::from("/app");
            let path = PathBuf::from("/shared/widget.contract");
            let public_name = |_: &Path| file;
            let response = (|| -> Result<(), Refusal> {
                // STOCK_OUTSIDE
                Ok(())
            })();
            response.unwrap_err().message().to_owned()
        };
        #[cfg(adapted)]
        let msg = edit_location_error(-9, file, test_id, None, head.line, head.col);
        println!(
            "{}",
            serde_json::json!(["outside", file, test_id, head.line, head.col, msg])
        );
    }
}
