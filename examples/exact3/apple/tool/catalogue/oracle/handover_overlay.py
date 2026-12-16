"""Finish the optional private branch and process-specific fixture names."""
import tier_overlay

entries={"handover":("at_handoff_read","catalogue_tests.rs",tier_overlay.private_case),
         "fixture":("fixture_directory","catalogue_tests.rs","catalogue_refuses_a_pre_store_stamp")}


def install(source,adapters,probes):
    if probes:
        source=tier_overlay.install(source,adapters,False)
    old='''        2 => {
            if let Some(dir) = tier_prebuilt(simulator) {
                if let Some(path) = private_prebuilt(&dir)? { return Ok(path); }
            }
            Catalogue::load(simulator)?.read(simulator)
        }'''
    assert source.count(old)==1
    source=source.replace(old,"        2 => at_handoff_read(simulator),")
    start=source.index("#[cfg(test)]\nfn fixture_directory(")
    end=source.index("\n}",start)+2
    stock=source[start:end].replace("fn fixture_directory(","fn at_original_fixture(",1)
    source=source[:start]+source[end:]
    body=(adapters/"handover.rs").read_text()
    if probes:
        body+="\n"+stock
        body+="\nfn at_original_handoff(simulator: bool) -> Result<PathBuf> "+old.split("=> ",1)[1]+"\n"
        before="        phase = crate::at_bridge::at_catalogue_handoff(phase, observed).unwrap();"
        assert body.count(before)==1
        body=body.replace(before,'''        phase = if std::env::var_os("AT_SKIP_handover").is_some() { 0 }
                else { crate::at_bridge::at_catalogue_handoff(phase, observed).unwrap() };
        if std::env::var_os("AT_REPLACE_handover").is_some() { phase = 0; }
        if std::env::var_os("AT_RETURN_RUST_at_handoff_read").is_some() {
            return at_original_handoff(simulator);
        }
        if phase == 0 { return Err("missing handoff".into()); }''')
        first=body.index("    let base = at_handoff_display(1,")
        last=body.index("    let leaf =",first)
        body=body[:first]+'''    let skip = std::env::var_os("AT_SKIP_fixture").is_some();
    let base = if skip { Vec::new() } else {
        '''+body[first:last].strip().split(" = ",1)[1][:-1]+'''
    };
    if std::env::var_os("AT_RETURN_RUST_fixture_directory").is_some() {
        return at_original_fixture(name);
    }
    if skip || std::env::var_os("AT_REPLACE_fixture").is_some() {
        return root().join("Cargo.toml/unavailable");
    }
'''+body[last:]
    else:
        before='let text = format!("{}/{}", totals[0].hits, totals[0].entries);'
        assert source.count(before)==1
        source=source.replace(before,'''let text = String::from_utf8(at_handoff_display(3,
                    totals[0].hits.to_string().as_bytes(), Some(totals[0].entries.to_string().as_bytes()))).unwrap();''')
    return source+"\n"+body+"\n"
