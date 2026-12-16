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
                .filter(|_| scope == 0 && key == "deploy")
                .map(|v| v.as_bytes().to_vec())
                .unwrap_or_else(|| crate::wire::value_bytes(v));
            let tag = crate::ast::ast_key(
                scope,
                key.as_bytes(),
                &value,
                host.has_ibex_runtime(),
                m.rust_mode("ios", true).ok() == Some("off"),
                mode.is_some(),
            )
            .unwrap();
            match tag {
                0 => continue,
                8..=10 => {
                    visit(tag - 7, v, m, host, reasons);
                    continue;
                }
                _ => (),
            }
            let part = |index| {
                let get = |d: &mut [u8]| {
                    crate::ast::ast_reason(tag, scope, index, key.as_bytes(), &value, d).unwrap()
                        as usize
                };
                let mut d = vec![0; get(&mut [])];
                assert_eq!(get(&mut d), d.len());
                String::from_utf8(d).unwrap()
            };
            push(reasons, &part(0), part(1), Some("app.json"), Some(part(2)));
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
    let count = crate::wire::size(parents.len());
    let mut marked: Vec<_> = (0..count)
        .map(|i| u8::from(sites.contains(&i)))
        .collect();
    match crate::ast::ast_sites(&parents, &boundaries, &mut marked).unwrap() {
        0 => marked
            .iter()
            .enumerate()
            .filter(|(_, m)| **m != 0)
            .map(|(i, _)| crate::wire::size(i))
            .collect(),
        1 => (0..count)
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

fn trim_label(plan: &Plan, site: NodesId) -> bool {
    use exact_schema::NodeType;
    let node = plan.node(site);
    let mut flags = vec![];
    for id in ancestor_nodes(plan, node.parent, node.arm) {
        let parent = plan.node(id);
        let selection = parent
            .bindings
            .iter()
            .any(|b| exact_core_plan::selection_binding(plan, &plan.binding(b)));
        flags.extend([
            selection as u8,
            (parent.node_type == NodeType::Control as u8) as u8,
            (parent.node_type == NodeType::Text as u8) as u8,
            (parent.node_type == NodeType::TextInput as u8) as u8,
        ]);
    }
    crate::ast::ast_trim(
        node.node_type == NodeType::Text as u8,
        exact_core_plan::selectable_text::<{ u32::MAX }>(plan, site),
        container_nodes(plan).any(|i| i == site),
        &flags,
    )
    .unwrap()
}

fn check_linked(
    host: &ArtifactSurfaceSet,
    candidate: &ArtifactSurfaceSet,
    reasons: &mut Vec<NativeReason>,
) {
    let bytes = if candidate.entries.is_empty() {
        vec![]
    } else {
        crate::wire::surface_rows(host, candidate)
    };
    let mut out = vec![0; 256];
    loop {
        let r = crate::ast::ast_containment(&bytes, &mut out).unwrap();
        match r {
            0 => return,
            -1 => out.resize(crate::wire::next_capacity(out.len()), 0),
            -2 => unreachable!("invalid module-schema projection"),
            _ => {
                let mut data = &out[..(-3 - r) as usize];
                while !data.is_empty() {
                    for i in 0..4 {
                        let len =
                            usize::from_str_radix(std::str::from_utf8(&data[..8]).unwrap(), 16)
                                .unwrap();
                        if i == 2 {
                            push(
                                reasons,
                                "surface_not_linked",
                                std::str::from_utf8(&data[8..8 + len]).unwrap(),
                                Some("app.contract"),
                                None,
                            )
                        }
                        data = &data[8 + len..];
                    }
                }
                return;
            }
        }
    }
}
