#[cfg(test)]
mod canvas_staging {
    use super::*;

    #[test]
    fn stage_and_refuse() {
        let root_dir = PathBuf::from(std::env::var_os("CANVAS_STAGE").unwrap());
        let blocked = root_dir.join("blocked");
        fs::create_dir_all(&root_dir).unwrap();
        fs::write(&blocked, "file").unwrap();
        let app = root().join("apple/tool/tests/canvas/resident");
        let plan =
            contract::compile(include_str!("../../tests/canvas/resident/app.contract")).unwrap();
        let options = Options {
            simulator: true,
            development: false,
            reference: false,
        };
        let mut rows = Vec::new();
        for kind in [ResidentKind::Canvas, ResidentKind::CanvasCalls] {
            for undrawn in [false, true] {
                let out = root_dir.join(format!("{}-{undrawn}", kind.calls()));
                write_shim(&app, &out, kind, undrawn).unwrap();
                for name in ["Cargo.toml", "Cargo.lock", "link.rs"] {
                    rows.push(fs::read_to_string(out.join("canvas-link").join(name)).unwrap());
                }
            }
        }
        // Abort before invoking Cargo. The runner binds the private target
        // below a regular file, which makes the last create_dir_all fail.
        for (source, out) in [(&blocked, &root_dir), (&app, &blocked), (&app, &root_dir)] {
            let result = prepare(
                source,
                out,
                options,
                Vec::new(),
                ResidentKind::Canvas,
                false,
                &plan,
            );
            rows.push(result.err().expect("expected staging refusal").to_string());
        }
        fs::write(
            std::env::var_os("CANVAS_STAGE_RESULT").unwrap(),
            serde_json::to_string(&rows).unwrap(),
        )
        .unwrap();
        fs::remove_dir_all(root_dir).unwrap();
    }
}
