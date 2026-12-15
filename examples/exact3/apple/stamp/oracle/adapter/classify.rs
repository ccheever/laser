fn classify_manifest(
    manifest: &contract::Manifest,
    template: &HostTemplate,
    reasons: &mut Vec<NativeReason>,
) {
    fn visit(
        scope: u32,
        obj: &serde_json::Value,
        m: &contract::Manifest,
        host: &HostTemplate,
        reasons: &mut Vec<NativeReason>,
    ) {
        let Some(map) = obj.as_object() else { return };
        for (key, v) in map.iter().collect::<BTreeMap<_, _>>() {
            let mode = v.pointer("/store/ios").and_then(|v| v.as_str());
            let value = mode
                .map(|v| v.as_bytes().to_vec())
                .unwrap_or_else(|| serde_json::to_vec(v).unwrap());
            let tag = crate::ast::ast_key(
                scope,
                key.as_bytes(),
                &value,
                host.has_ibex_runtime(),
                m.rust_mode("ios", true).ok() == Some("off"),
                mode.is_some(),
            )
            .unwrap();
            let path = ["", "app.", "host.", "host.ios."][scope as usize];
            let pointer = format!("/{}{key}", path.replace('.', "/"));
            let (kind, detail, where_) = match tag {
                0 => continue,
                1 => (
                    "unknown_manifest_key",
                    format!("unclassified key `{path}{key}` fails closed"),
                    pointer,
                ),
                2 => (
                    "raw_plist_or_entitlements_refused",
                    format!("raw `host.ios.{key}` dictionaries are refused"),
                    pointer,
                ),
                3 => (
                    "manifest_native_binary",
                    format!("`{path}{key}` requires a native iOS binary"),
                    pointer,
                ),
                4 => (
                    "ota_store_requires_native_binary",
                    format!(
                        "deploy.store.ios = {:?} links the OTA store (LLP 1172.014 E1)",
                        mode.unwrap()
                    ),
                    "/deploy/store/ios".into(),
                ),
                5 => (
                    "ibex_runtime_unlinked",
                    format!("`{key}` requires runtime/ibex3 in host surface_set (LLP 1208)"),
                    pointer,
                ),
                6 => (
                    "sqlite_unlinked",
                    "`link` requests `sqlite`, excluded from prebuilt hosts (rules/DEFERRED.md)"
                        .into(),
                    pointer,
                ),
                7 => (
                    "manifest_native_binary",
                    format!("`link` requests native capabilities: {v}"),
                    pointer,
                ),
                8..=10 => {
                    visit(tag - 7, v, m, host, reasons);
                    continue;
                }
                _ => unreachable!(),
            };
            push(reasons, kind, detail, Some("app.json"), Some(where_));
        }
    }
    visit(0, &manifest.json, manifest, template, reasons)
}

fn scan_dir(
    root: &Path,
    dir: &Path,
    template: &HostTemplate,
    reasons: &mut Vec<NativeReason>,
) -> Result<(), StampError> {
    for entry in sorted_entries(dir)? {
        let name = entry.file_name();
        let Some(s) = name.to_str() else { continue };
        if crate::ast::ast_ignore(s.as_bytes()).unwrap() {
            continue;
        }
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)
            .map_err(|e| StampError::new("stamp.io", format!("stat `{}`: {e}", path.display())))?;
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        match crate::ast::ast_scan(
            s.as_bytes(),
            dir == root,
            meta.is_dir(),
            meta.is_file(),
            template.has_ibex_runtime(),
        )
        .unwrap()
        {
            0 => {}
            1 => scan_dir(root, &path, template, reasons)?,
            2 => push(
                reasons,
                "native_module_dir",
                format!("native directory `{rel}/`"),
                Some(&rel),
                None,
            ),
            3 => push(
                reasons,
                "ibex_runtime_unlinked",
                "app.ts requires runtime/ibex3 in host surface_set",
                Some("app.ts"),
                None,
            ),
            4 => push(
                reasons,
                "native_source_file",
                format!("native source file `{rel}`"),
                Some(&rel),
                None,
            ),
            _ => unreachable!(),
        }
    }
    Ok(())
}

fn vector_descendants(plan: &Plan, sites: BTreeSet<u32>) -> BTreeSet<u32> {
    let parents: Vec<_> = plan
        .nodes
        .iter()
        .map(|n| n.parent.map_or(u32::MAX, |p| p.0))
        .collect();
    let boundaries: Vec<_> = container_nodes(plan)
        .skip(plan.nodes.iter().filter(|n| n.parent.is_some()).count())
        .map(|p| p.0)
        .collect();
    let mut marked: Vec<_> = (0..parents.len())
        .map(|i| u8::from(sites.contains(&(i as u32))))
        .collect();
    match crate::ast::ast_sites(&parents, &boundaries, &mut marked).unwrap() {
        0 => marked
            .iter()
            .enumerate()
            .filter(|(_, m)| **m != 0)
            .map(|(i, _)| i as u32)
            .collect(),
        1 => (0..parents.len() as u32)
            .filter(|i| {
                let ids: Vec<_> = ancestor_nodes(plan, Some(NodesId(*i)), None)
                    .iter()
                    .map(|x| x.0)
                    .collect();
                crate::ast::ast_descendant(&ids, &marked).unwrap()
            })
            .collect(),
        _ => unreachable!(),
    }
}

pub fn native_row_default(
    plan: &Plan,
    node: &exact_plan::NodesRow,
    b: &exact_plan::BindingsRow,
    glyph_conflict: bool,
) -> bool {
    use exact_schema::{metrics, MetricValue};
    let Some(id) = exact_core_plan::direct(plan.code(b.expr), exact_plan::Opcode::Str) else {
        return false;
    };
    let value = plan.str(exact_plan::StrId(id));
    let fixed = exact_core_plan::theme_fixed_literal(plan, value).is_some();
    let unset = metrics::named(value).is_some_and(|v| {
        matches!(
            metrics::value(v, metrics::Column::Web),
            MetricValue::Text("unset")
        )
    });
    crate::ast::ast_row_default(
        b.kind == BindingKind::Style,
        b.written,
        glyph_conflict,
        b.id.into(),
        node.node_type.into(),
        value.as_bytes(),
        fixed,
        unset,
    )
    .unwrap()
}
