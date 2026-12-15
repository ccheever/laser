// The generator supplies the test's Rust literals and fixture writer verbatim.
use contract::{CompileSession, Stop, WorkspacePolicy};
use std::fs;
use std::path::Path;
use std::sync::Arc;
include!(concat!(env!("TMPDIR"), "/fixtures.rs"));

fn bytes(text: &str) -> String {
    let mut result = String::from("b\"");
    for x in text.bytes() {
        if (32..=126).contains(&x) && x != b'"' && x != b'\\' {
            result.push(x as char);
        } else {
            result.push_str(&format!("\\x{x:02x}"));
        }
    }
    result.push('"');
    result
}

fn overlays(dir: &Path) {
    let app = dir.join("app.contract");
    fs::create_dir(dir.join("editor")).unwrap();
    let alias = dir.join("editor/../helper.contract");
    let helper = dir.join("helper.contract");
    let original = dir.join("original.contract");
    let dangling = dir.join("dangling.contract");
    std::os::unix::fs::symlink(&original, &dangling).unwrap();
    let mut session = CompileSession::new();
    let policy = WorkspacePolicy::new(dir, 16384, 262144).unwrap();
    session.set_workspace_policy(Some(policy));
    let texts = [OVERLAY_A, OVERLAY_B, LABEL];
    let paths = [&app, &alias, &helper, &dangling, &original];
    println!("pub fn test_cli_overlay_oracle() -> bool:\n\tfacets no_gc, fuel");
    println!("\tvar m: FixedArray[u32, 16]=fixed_new()\n\tvar n: u32=0");
    println!("\tvar s=cli_compile_session_new(cache: 0, overlays: 1)");
    println!("\tlet _=cli_compile_session_set_workspace_policy(edit s:, policy: 17)");
    let expected = if session.workspace_policy().is_some() {
        17
    } else {
        u32::MAX
    };
    println!("\tif cli_compile_session_workspace_policy(s)!={expected}: return false");
    for (index, id) in [(0, 0), (1, 2), (2, 1), (3, 2), (0, 1), (4, 0)] {
        session.set_contract_overlay(paths[index], texts[id]);
        let canonical = if index == 1 { 2 } else { index };
        println!(
            "\tn=cli_compile_session_set_contract_overlay(edit entries: m.as_mut_slice(), count: n, raw: {index}, key: {canonical}, text: {id})"
        );
        for (i, path) in paths.iter().enumerate() {
            let key = if i == 1 { 2 } else { i };
            let result = session
                .contract_overlay(path)
                .map(|t| texts.iter().position(|p| *p == t).unwrap() as u32)
                .unwrap_or(u32::MAX);
            println!(
                "\tif cli_compile_session_contract_overlay(entries: m.as_slice(), count: n, raw: {i}, key: {key})!={result}: return false"
            );
        }
    }
    session.set_design_overlay(Some((alias, Arc::from(texts[1]))));
    println!("\tvar design: FixedArray[u32, 2]=fixed_new()");
    println!(
        "\tlet _=cli_compile_session_set_design_overlay(edit design: design.as_mut_slice(), key: 2, text: 1)"
    );
    for (i, path) in [&app, &helper].iter().enumerate() {
        let result = session
            .design_overlay(path)
            .map(|t| texts.iter().position(|p| *p == t).unwrap() as u32)
            .unwrap_or(u32::MAX);
        println!(
            "\tif cli_compile_session_design_overlay(design: design.as_slice(), key: {})!={result}: return false",
            i * 2
        );
    }
    session.clear_contract_overlays();
    session.set_design_overlay(None);
    assert!(session.contract_overlay(&app).is_none() && session.design_overlay(&helper).is_none());
    println!("\tn=cli_compile_session_clear_contract_overlays(edit entries: m.as_mut_slice())");
    println!(
        "\tlet _=cli_compile_session_set_design_overlay(edit design: design.as_mut_slice(), key: 4294967295, text: 4294967295)"
    );
    println!(
        "\treturn n==0 and cli_compile_session_design_overlay(design: design.as_slice(), key: 2)==4294967295\n"
    );
}

fn retention(dir: &Path) {
    let mut s = CompileSession::new();
    let entry = dir.join("app.contract");
    fs::write(&entry, OVERLAY_A).unwrap();
    let mut kept = s.retention_build(&entry, None).kept;
    assert!(kept.is_some());
    println!("pub fn test_cli_retention_oracle() -> bool:\n\tfacets no_gc, fuel");
    for (turn, (id, stop)) in [
        (0, Stop::View),
        (1, Stop::Refusal),
        (0, Stop::Refusal),
        (2, Stop::View),
    ]
    .into_iter()
    .enumerate()
    {
        let src = [OVERLAY_A, OVERLAY_B, BROKEN][id];
        fs::write(&entry, src).unwrap();
        let result = s.check_path_reusing(&entry, &mut kept, stop);
        let tag = u32::from(stop == Stop::Refusal);
        let reuse = u32::from(result.reused);
        let first = if result.first.is_some() { 55 } else { u32::MAX };
        let returned = if result.reused { 4 } else { 3 };
        assert!(kept.is_some());
        println!(
            "\tif not cli_test_check_reuse(tag: {tag}, file: {id}, first: {first}, reused: {reuse}, returned: {returned}): return false"
        );
        eprintln!(
            "check {turn} reused={} first={:?}",
            result.reused,
            result.first.map(|e| e.id)
        );
    }
    println!("\treturn true\n");
}

fn cache(dir: &Path) {
    let mut s = CompileSession::new();
    let app = dir.join("app.contract");
    println!(
        "pub fn test_cli_cache_oracle() -> bool:\n\tfacets no_gc, fuel\n\tvar stats: FixedArray[u64, 7]=fixed_new()\n\tvar table: FixedArray[u64, 57]=fixed_new()"
    );
    for src in [OVERLAY_A, OVERLAY_A, OVERLAY_B, BROKEN, BROKEN, OVERLAY_A] {
        fs::write(&app, src).unwrap();
        let success = s.compile_path(&app).is_ok();
        let st = s.cache_stats();
        println!(
            "\tif not cli_test_cache_event(edit stats: stats.as_mut_slice(), edit table: table.as_mut_slice(), kind: 0, path: 1, src: {}, clean: {success}, hits: {}, misses: {}): return false",
            bytes(src),
            st.file_hits,
            st.file_misses
        );
    }
    println!("\tlet _=cli_session_cache_clear(edit table: table.as_mut_slice())");
    s.clear_cache();
    for src in [PIN, PIN, "not a design", "not a design", PIN] {
        let success = s.parse_design(src).is_ok();
        let st = s.cache_stats();
        println!(
            "\tif not cli_test_cache_event(edit stats: stats.as_mut_slice(), edit table: table.as_mut_slice(), kind: 1, path: 0, src: {}, clean: {success}, hits: {}, misses: {}): return false",
            bytes(src),
            st.design_hits,
            st.design_misses
        );
    }
    println!("\tlet _=cli_session_cache_clear(edit table: table.as_mut_slice())");
    s.clear_cache();
    fs::write(&app, DATA_APP).unwrap();
    fs::write(dir.join("helper.contract"), TAG).unwrap();
    for src in [DATA_A, DATA_A, DATA_B, DATA_A] {
        fs::write(dir.join("items.json"), src).unwrap();
        s.compile_path(&app).unwrap();
        let st = s.cache_stats();
        println!(
            "\tif not cli_test_cache_event(edit stats: stats.as_mut_slice(), edit table: table.as_mut_slice(), kind: 2, path: 4, src: {}, clean: true, hits: {}, misses: {}): return false",
            bytes(src),
            st.data_hits,
            st.data_misses
        );
    }
    println!("\treturn true\n");
}

fn main() {
    let dir = std::env::temp_dir().join(format!("session-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    overlays(&dir);
    retention(&dir);
    cache(&dir);
    fs::remove_dir_all(&dir).unwrap();
}
