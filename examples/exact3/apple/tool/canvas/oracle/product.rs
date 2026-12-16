// Installed alongside the unmodified private functions in scratch.
#[cfg(test)]
mod canvas_reference {
    use super::*;
    use serde_json::json;

    fn plan_row(source: &str) -> serde_json::Value {
        use exact_plan::EventKind::{Blur, Change, Focus, Hover, Key};
        let p = contract::compile(source).unwrap();
        let c = Configuration::for_plan(&p);
        let mut nodes = Vec::new();
        let mut names = Vec::new();
        for row in p.nodes.iter() {
            nodes.push(row.node_type);
            let (off, n) = if let Some(s) = row.surface {
                let name = p.str(p.surface(s).name);
                let off = names.len() as u32;
                names.extend_from_slice(name.as_bytes());
                (off, name.len() as u32)
            } else {
                (u32::MAX, 0)
            };
            nodes.extend(off.to_le_bytes());
            nodes.extend(n.to_le_bytes());
        }
        let mut handlers = Vec::new();
        for n in p.nodes.iter() {
            handlers.push(n.node_type);
            handlers.extend([0u8; 20]);
            handlers.extend(n.handlers.start.to_le_bytes());
            handlers.extend(n.handlers.len.to_le_bytes());
            handlers.extend([0u8; 4]);
        }
        let events: Vec<u8> = p.handlers.iter().map(|h| h.event as u8).collect();
        let providers = [
            crate::selection::native(&p, "Image"),
            crate::selection::secure_field_text(&p),
            crate::selection::separator_keys(&p),
            super::super::images::plan_uses_image_load(&p),
            crate::selection::accessibility_hidden(&p),
            crate::selection::status_announcements(&p),
            prebuilt::authored_inert(&p),
            crate::selection::prompt_fields(&p),
            crate::selection::clock(&p),
        ];
        let tags = [Change, Key, Blur, Focus, Hover].map(|e| e as u8);
        let err = crate::recorded_canvas::check_plan(&p)
            .err()
            .unwrap_or_default();
        json!([
            nodes,
            names,
            err,
            handlers,
            events,
            providers,
            tags,
            bits(c)
        ])
    }

    fn bits(c: Configuration) -> usize {
        [
            c.images,
            c.field_events,
            c.secure_field,
            c.field_change,
            c.field_submit,
            c.field_keys,
            c.hover,
            c.accessibility_hidden,
            c.status_announcements,
            c.authored_inert,
            c.prompt_fields,
            c.seek_clock,
        ]
        .iter()
        .enumerate()
        .map(|(i, &b)| (b as usize) << i)
        .sum()
    }

    fn switches(mask: usize, kind: ResidentKind, development: bool) -> serde_json::Value {
        let b = |i: u32| mask & (1usize << i) != 0;
        let c = Configuration {
            images: b(0),
            field_events: b(1),
            secure_field: b(2),
            field_change: b(3),
            field_submit: b(4),
            field_keys: b(5),
            hover: b(6),
            accessibility_hidden: b(7),
            status_announcements: b(8),
            authored_inert: b(9),
            prompt_fields: b(10),
            seek_clock: b(11),
        };
        let product = CanvasProduct {
            archive: PathBuf::new(),
            rust_flags: String::new(),
            rust_features: String::new(),
            drawers: Vec::new(),
            fixture: false,
            images: b(0),
            field_events: b(1),
            secure_field: b(2),
            field_change: b(3),
            field_submit: b(4),
            field_keys: b(5),
            hover: b(6),
            accessibility_hidden: b(7),
            status_announcements: b(8),
            authored_inert: b(9),
            prompt_fields: b(10),
            clock: b(11),
        };
        let (mut header, mut swift) = (String::new(), String::new());
        product.emit_clock(&mut header, &mut swift);
        let defs = prebuilt::Recipe::new(kind)
            .swift_defines()
            .collect::<Vec<_>>();
        let flags = prebuilt::Recipe::new(kind).rust_flags(development);
        let defines = product.resident_swift_defines(kind);
        assert!(defines.starts_with(&defs));
        let inputs = product.swift_input_flags().collect::<Vec<_>>();
        let rust = c.rust_flags(kind, development);
        let args = cargo_args(
            &["build", "--message-format=json-render-diagnostics"],
            "target",
            Path::new("output"),
            Path::new("manifest"),
            &rust,
        )
        .unwrap();
        json!([
            mask,
            header,
            swift,
            inputs.join("\0"),
            defines[defs.len()..].join("\0"),
            flags,
            rust,
            args.join("\0")
        ])
    }

    #[test]
    fn harvest() {
        let sources: Vec<String> =
            serde_json::from_slice(&fs::read(std::env::var("CANVAS_SOURCES").unwrap()).unwrap())
                .unwrap();
        let plans = sources.iter().map(|s| plan_row(s)).collect::<Vec<_>>();
        let mut flags = Vec::new();
        for (i, mask) in [
            0, 1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4095, 2730, 1365,
        ]
        .into_iter()
        .enumerate()
        {
            flags.push(switches(
                mask,
                if i % 2 == 0 {
                    ResidentKind::Canvas
                } else {
                    ResidentKind::CanvasCalls
                },
                i % 3 == 0,
            ));
        }
        let manifest = Path::new("canvas-link/Cargo.toml");
        let selected = json!({"reason":"compiler-artifact","manifest_path":manifest,
            "target":{"crate_types":["staticlib"]},"filenames":["cargo-products/selected.a"]});
        let mut dependency = selected.clone();
        dependency["manifest_path"] = json!("dependency/Cargo.toml");
        dependency["filenames"] = json!(["cargo-products/dependency.a"]);
        let mut other = selected.clone();
        other["target"]["crate_types"] = json!(["rlib"]);
        let mut mixed = selected.clone();
        mixed["filenames"] = json!([null, ".a", "f.b", "p/ü.a", "z.a"]);
        mixed["target"]["crate_types"] = json!([null, "staticlib"]);
        mixed["manifest_path"] = json!("./wrong");
        let mut good = mixed.clone();
        good["manifest_path"] = json!("canvas-link//./Cargo.toml");
        let lines = [
            format!("{dependency}\n{other}"),
            format!("{dependency}\n{other}\n{selected}"),
            format!("{selected}\n{selected}"),
            format!("{mixed}\n{good}"),
            format!("{{\n{selected}\r\n"),
            selected.to_string().replace("selected", "\\u0073elected"),
            String::new(),
        ];
        let archives = lines.map(|input| {
            let answer = match product_archive(&input, manifest) {
                Ok(p) => format!("+{}", p.display()),
                Err(e) => format!("!{e}"),
            };
            json!([input, manifest, answer])
        });
        let output = json!({"plans":plans,"flags":flags,"archives":archives,"header":header()});
        fs::write(std::env::var("CANVAS_ROWS").unwrap(), output.to_string()).unwrap();
    }
}
