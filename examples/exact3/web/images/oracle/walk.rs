#[test]
fn web_images_flow_vectors() {
    use std::io::Write;
    let mut dst = std::fs::File::create(std::env::var("FLOW_VECTORS").unwrap()).unwrap();
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let mut depths = fs::File::create(
        PathBuf::from(std::env::var("FLOW_VECTORS").unwrap()).with_file_name("depths.tsv"),
    )
    .unwrap();
    let mut fields = vec![];
    for idx in 0..=65 {
        fields = push_field_path(fields, idx);
        writeln!(
            depths,
            "{idx}\t{}\t{}",
            fields.len(),
            fields.last().unwrap()
        )
        .unwrap();
    }
    for src in INPUTS {
        let p = contract::compile(src).unwrap_or_else(|e| panic!("{src} {e:?}"));
        let plan = Plan::new(&p);
        let mut seeds = vec![];
        for (site, node) in plan.view_nodes() {
            for id in node.bindings.iter() {
                let b = plan.binding(id);
                if b.kind == BindingKind::Prop && b.id == PropId::ImageSource as u16 {
                    seeds.push((
                        b.expr,
                        crate::projection::enclosing_arm(&plan, NodesId(site as u32)),
                    ));
                }
            }
        }
        let (rows, text) = ImagePlan::new(&plan).encode(&seeds);
        let mut answer = vec![];
        for s in dynamic_asset_sources(&plan, &seeds) {
            answer.extend((s.len() as u32).to_le_bytes());
            answer.extend(s.as_bytes());
        }
        writeln!(
            dst,
            "{}\t{}\t{}\t{}",
            hex(&rows),
            hex(&text),
            hex(&answer),
            answer.len()
        )
        .unwrap();
    }
}

// Exercise the pin's real metadata, identity, hashing and publication state.
#[test]
fn web_images_cache_vectors() {
    use std::io::Write;
    let mut dst = fs::File::create(
        PathBuf::from(std::env::var("FLOW_VECTORS").unwrap()).with_file_name("cache.tsv"),
    )
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path();
    let source = "assets/picture.svg";
    let p = contract::compile("component Asset\n  view\n    image \"assets/picture.svg\" alt=\"Picture\" width=16 height=16\n").unwrap();
    let plan = Plan::new(&p);
    fs::create_dir(app.join("assets")).unwrap();
    let data = br#"<svg width="16" height="16"/>"#;
    fs::write(app.join(source), data).unwrap();
    let hex = |s: &[u8]| s.iter().map(|b| format!("{b:02x}")).collect::<String>();
    for bits in 0..16 {
        let emit = bits & 4 != 0;
        let mut resolve = |path: &Path| fs::canonicalize(path);
        let mut old = collect(&plan, app, None, true, &mut resolve).unwrap();
        let entry = old.fingerprints.get_mut(source).unwrap();
        if bits & 1 == 0 {
            entry.dims = None;
        }
        if bits & 2 != 0 {
            entry
                .installed(&app.join(source), app.join(source), Some(17))
                .unwrap();
        }
        if bits & 8 != 0 {
            entry.stamp.len += 1;
        }
        let got = collect(&plan, app, Some(&old.fingerprints), emit, &mut resolve).unwrap();
        let fp = &got.fingerprints[source];
        let (w, h) = got.dims()[source];
        let mut digest = Sha256::new();
        fingerprint(&mut digest, &got.fingerprints, &BTreeMap::new());
        writeln!(
            dst,
            "{bits}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{w}\t{h}\t{}\t{:x}",
            hex(data),
            got.reads,
            got.hashed,
            got.files.len(),
            fp.digest,
            got.urls()[source],
            fp.emitted.is_some() as u8,
            hex(source.as_bytes()),
            digest.finalize()
        )
        .unwrap();
    }
}
