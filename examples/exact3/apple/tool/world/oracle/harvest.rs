use super::{audit as r, *};
use r::WorldRendererPolicy;
use std::{collections::BTreeSet, fs, ops::Range};

// The original test module imports its parent. This parent observes every
// argument and result and forwards the original value to the assertion.
#[path = "build/world_audit_tests.rs"]
mod tests;

fn expected_world_exports(s: &str) -> Result<BTreeSet<String>> {
    let v = r::expected_world_exports(s);
    record("exports", json!([s]), &v, |x| frame(x));
    v
}
fn verify_isolated_exports(s: &str, want: &BTreeSet<String>) -> Result<()> {
    let v = r::verify_isolated_exports(s, want);
    record("verify", json!([s, frame(want)]), &v, |_| vec![]);
    v
}
fn audit_archive_symbols(s: &str) -> Result<usize> {
    let v = r::audit_archive_symbols(s);
    record("symbols", json!([s]), &v, |x| x.to_string().into_bytes());
    v
}
fn find_embedded_ranges(s: &[u8], blobs: &[Vec<u8>]) -> Vec<Range<usize>> {
    let v = r::find_embedded_ranges(s, blobs);
    emit("ranges", json!([s, frame(blobs)]), ranges(&v), false);
    v
}
fn ranges(v: &[Range<usize>]) -> Vec<u8> {
    v.iter()
        .flat_map(|p| [p.start as u32, p.end as u32])
        .flat_map(u32::to_le_bytes)
        .collect()
}
fn audit_object_bytes(s: &[u8], excluded: &[Range<usize>], markers: &[&str]) -> Result<()> {
    let v = r::audit_object_bytes(s, excluded, markers);
    record(
        "audit",
        json!([s, ranges(excluded), frame(markers)]),
        &v,
        |_| vec![],
    );
    v
}
fn merged_encoded_rustflags(enc: Option<&str>, plain: Option<&str>, extra: &[&str]) -> String {
    let v = r::merged_encoded_rustflags(enc, plain, extra);
    emit(
        "flags",
        json!([enc.unwrap_or(""), plain.unwrap_or(""), frame(extra)]),
        v.as_bytes().to_vec(),
        false,
    );
    v
}
fn shader_bundle_filename(i: usize) -> String {
    let v = r::shader_bundle_filename(i);
    emit("filename", json!([i, false]), v.as_bytes().to_vec(), false);
    v
}
fn bake_target_name(s: &str) -> Result<&'static str> {
    let v = r::bake_target_name(s);
    record("bake_target", json!([s]), &v, |x| x.as_bytes().to_vec());
    v
}
fn resolve_renderer_policy(dir: &Path, pkg: &str) -> Result<WorldRendererPolicy> {
    let v = r::resolve_renderer_policy(dir, pkg);
    let doc = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    let ex = dir.join("examples/bake_shaders.rs").is_file();
    record(
        "renderer",
        json!([doc, pkg, "Cargo.toml", ex, false, false]),
        &v,
        |x| vec![*x as u8],
    );
    v
}
fn derive_world_dev_markers(dirs: &[std::path::PathBuf]) -> Vec<String> {
    let v = r::derive_world_dev_markers(dirs);
    let data = dirs.iter().map(|p| fs::read(p.join("src/dev.rs")).unwrap());
    emit("markers", json!([frame(data)]), frame(&v), false);
    v
}
fn require_verifier_success(ok: bool, pkg: &str, target: &str, path: &Path) -> Result<()> {
    let v = r::require_verifier_success(ok, pkg, target, path);
    record(
        "bundle",
        json!([false, ok, target, pkg, path]),
        &v,
        |_| vec![],
    );
    v
}
#[test]
fn boundaries() {
    for s in ["","//exact_world_close()\nexact_world_mount()","exact_world_mount/**/() exact_world_close\u{a0}() exact_world_() xexact_world_bad() exact_world_mount() /* unfinished","exact_world_mount()\nexact_world_close()\nexact_world_A9_ () // exact_world_foo()"] {
        let _=expected_world_exports(s);
    }
    for s in ["","T  hello\r\n1234 t\nÉ:","a F naga::thing with spaces\n4naga\nlibnaga\n_development::\n11development\nagent_driver\ndev_driver\nexact_session::test_driver\nnaga::ninth", "000\u{a0}t\tnaga::thing\nU agent_driver", " __ZN15exact_game_core11development8reserved\n15exact_game_core11development13capsule_input\n15exact_game_core11development8delivery\n15exact_game_core11development9recording"]{
        let _=audit_archive_symbols(s);
    }
    let want = BTreeSet::from(["_x".into(), "_y".into()]);
    for s in [
        "file:\n \t\n",
        " T _x\n_y\n_y\n",
        "0 T _y\n_x\n_z\n_a",
        "_x\n_z",
    ] {
        let _ = verify_isolated_exports(s, &want);
    }
    let _ = find_embedded_ranges(
        b"aaaa",
        &[vec![], b"aa".to_vec(), b"aaa".to_vec(), b"aaaaa".to_vec()],
    );
    for m in [
        "@vertex",
        "@fragment",
        "@compute",
        "@workgroup_size",
        "fn vs_main",
        "fn fs_main",
        "@group(",
        "@binding(",
        "var<uniform>",
        "var<storage",
        "fn exact_cloud_transmittance",
        "fn fx_translucency",
        "fn exact_road_elevation",
        "fn particle_picture",
        "fn sdf_box",
        "lit_payloads[",
    ] {
        let _ = audit_object_bytes(m.as_bytes(), &[], &[]);
    }
    for r in [0..1, 1..2, 7..8, 8..9, 1..1] {
        let _ = audit_object_bytes(b"!@vertex", &[r], &["", "@vertex"]);
    }
    let _ = audit_object_bytes(b"aaa", &[0..1], &["aa"]);
    let _ = audit_object_bytes(b"ababa", &[0..2], &["", "aba"]);
    let object = b"xx exact.dev/reset yy";
    for markers in [&["", "exact.dev/reset"][..], &["", ""], &["exact.dev/reset", ""], &["", "absent"]] {
        let _ = audit_object_bytes(object, &[], markers);
    }
    for span in [0..3, 3..4, 17..18, 18..21] {
        let _ = audit_object_bytes(object, &[span], &["", "", "exact.dev/reset"]);
    }
    for line in ["09AFaf T naga::low", "12Z T naga::bad", "00 TT naga::bad", "00 naga::bad", "00 1 naga::bad", "T naga::ok", "xyz naga::bad", "0 T"] {
        let _ = audit_archive_symbols(line);
    }
    for (a, b) in [
        ("\x1f", "ignore"),
        ("", "\t\na\x0cb\x0bc d\r"),
        ("", "\u{a0}"),
        ("a\x1f\x1fb", ""),
    ] {
        merged_encoded_rustflags(Some(a), Some(b), &["", "extra", ""]);
    }
    for i in [0, 9, 10, usize::MAX] {
        shader_bundle_filename(i);
        emit(
            "filename",
            json!([i, true]),
            r::asset_bundle_filename(i).into_bytes(),
            false,
        );
    }
    for s in [
        "aarch64-apple-ios-simX",
        "",
        "aarch64-apple-iosx",
        "aarch64-apple-darwin!",
        "\0\n\t\r\"\\é\u{301}",
    ] {
        let _ = bake_target_name(s);
    }
    for s in ["","\"exact.dev/z\" \"exact.dev/a\" \"exact.dev/a\" \"exact.dev/\" \"exact.dev/{x}\" \"exact.dev/open"] {
        let tmp=tempfile::tempdir().unwrap();
        fs::create_dir(tmp.path().join("src")).unwrap();
        fs::write(tmp.path().join("src/dev.rs"),s).unwrap();
        derive_world_dev_markers(&[tmp.path().into()]);
    }
    for s in [
        "",
        "example = [{name='bake_shaders'}]",
        "[example.fake]\nname='bake_shaders'",
        "[[example]]\nname='bake_shaders'",
        "[package.metadata.exact.world]\nrenderer='baked'",
        "[package.metadata.exact.world]\nrenderer='weird'",
        "[package.metadata.exact.world]\nrenderer='none'\n[dependencies]\nexact-game-hosted='1'",
        "[package.metadata.exact.world]\nassets=true",
        "[package.metadata.exact.world]\nassets=false",
        "[package.metadata.exact.world]\nassets='maybe'",
        "bad = [",
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("Cargo.toml");
        fs::write(&path, s).unwrap();
        let fix = |e: Box<dyn std::error::Error>| -> Box<dyn std::error::Error> {
            e.to_string()
                .replace(path.to_str().unwrap(), "Cargo.toml")
                .into()
        };
        let v = r::resolve_renderer_policy(tmp.path(), "pkg").map_err(fix);
        record(
            "renderer",
            json!([s, "pkg", "Cargo.toml", false, false, false]),
            &v,
            |x| vec![*x as u8],
        );
        let a = r::world_requires_assets(tmp.path(), "pkg").map_err(fix);
        record(
            "renderer",
            json!([s, "pkg", "Cargo.toml", false, true, false]),
            &a,
            |x| vec![*x as u8],
        );
    }
    let mut seed = 17u32;
    for i in 0..40 {
        let mut bytes = b"EXASBND1\x01abcd".to_vec();
        if i < 13 {
            bytes.truncate(i);
        } else if i > 13 && i < 23 {
            bytes[i - 14] = 0;
        } else if i > 13 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            bytes[8] = seed as u8;
            bytes.push((seed >> 8) as u8);
        }
        let v = r::verify_asset_bundle_magic(&bytes, "pkg", Path::new("out"));
        record(
            "bundle",
            json!([true, false, bytes, "pkg", "out"]),
            &v,
            |_| vec![],
        );
    }
}
#[test]
fn missing_manifest() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("Cargo.toml");
    let reason = fs::read_to_string(&path).unwrap_err().to_string();
    let err = r::resolve_renderer_policy(tmp.path(), "pkg")
        .unwrap_err()
        .to_string();
    let stable = err
        .replace(path.to_str().unwrap(), "Cargo.toml")
        .replace(&reason, "missing");
    emit(
        "renderer",
        json!(["missing", "pkg", "Cargo.toml", false, false, true]),
        stable.into_bytes(),
        true,
    );
}
