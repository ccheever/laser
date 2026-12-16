// Reuse the original model calls from audit.rs. The catalog only associates
// each observed string with the structured event checked by gv_audit_next.
fn check(file: &mut std::fs::File, op: u64, data: &[u64], labels: Catalog, bytes: Option<u64>) {
    let Some(model) = model::selected() else {
        assert!(model::take_violations().is_empty());
        return;
    };
    for text in model::take_violations() {
        let name = text.strip_prefix(&format!("{model:?}: ")).unwrap();
        let matches: Vec<_> = labels.iter().filter(|(_, s)| s == name).collect();
        assert_eq!(matches.len(), 1, "{text}");
        let mut q = vec![op, model as u64, 4 + data.len() as u64, matches[0].0];
        q.extend_from_slice(data);
        if let Some(n) = bytes {
            q[11] = n
        }
        let base = q.len();
        let words = text.len().div_ceil(8);
        let mut fields = vec![(base, 1 + words as u64), (base + 1, text.len() as u64)];
        for (i, part) in text.as_bytes().chunks(8).enumerate() {
            let mut w = [0; 8];
            w[..part.len()].copy_from_slice(part);
            fields.push((base + 2 + i, u64::from_le_bytes(w)));
        }
        q.resize(base + 2 + words, 0);
        // Only one copy of duplicate input/answer pairs goes in the replay.
        thread_local! {static SEEN:std::cell::RefCell<std::collections::HashSet<Vec<u64>>>=Default::default();}
        let fresh = SEEN.with(|s| s.borrow_mut().insert(q.clone()));
        if fresh {
            writeln!(
                file,
                "start {}",
                q.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
            )
            .unwrap()
        }
        assert_eq!(
            runtime_bridge::gv_note_next(&mut q, 0, 0).unwrap(),
            90,
            "request mismatch {text} {q:?}"
        );
        assert_eq!(q[0], 90);
        for &(i, v) in &fields {
            assert_eq!(
                q[i],
                v,
                "field {i}: {text}, got {:?}",
                String::from_utf8_lossy(
                    &q[base + 2..]
                        .iter()
                        .flat_map(|w| w.to_le_bytes())
                        .collect::<Vec<_>>()
                )
            );
        }
        if fresh {
            writeln!(
                file,
                "step 0|0|90|{}.",
                fields
                    .iter()
                    .map(|(i, v)| format!("{i}={v}"))
                    .collect::<Vec<_>>()
                    .join(",")
            )
            .unwrap()
        }
    }
}
fn every_format(out: &mut std::fs::File) {
    model::select(Some(model::Model::Minimum11));
    let usage = vk::ImageUsageFlags::from_raw(55);
    let features = vk::FormatFeatureFlags::SAMPLED_IMAGE
        | vk::FormatFeatureFlags::COLOR_ATTACHMENT
        | vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT
        | vk::FormatFeatureFlags::TRANSFER_SRC
        | vk::FormatFeatureFlags::TRANSFER_DST;
    for raw in [
        9, 37, 43, 44, 50, 83, 97, 98, 100, 103, 106, 109, 126, 145, 146, 157, 158, 171, 172,
    ] {
        let f = vk::Format::from_raw(raw);
        let s = vk::SampleCountFlags::TYPE_1;
        let extent = vk::Extent3D {
            width: 1,
            height: 1,
            depth: 1,
        };
        model::image(
            &vk::ImageCreateInfo::default()
                .format(f)
                .usage(usage)
                .extent(extent)
                .samples(s)
                .array_layers(1),
        );
        check(
            out,
            2,
            &[raw as u64, 55, 1, 1, 1, 1, 1, 0],
            vec![(2, format!("image {f:?} without {features:?}"))],
            None,
        );
    }
}
