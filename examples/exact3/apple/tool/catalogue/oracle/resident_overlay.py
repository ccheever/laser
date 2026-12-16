"""Substitute the resident command before it can open a lock or run Cargo."""
entries={
    "resident": ("compile_resident_with","device_inputs_tests.rs","verified_resident_intermediates_are_reused_under_their_key"),
}
more=["a_refused_resident_build_leaves_no_reusable_intermediates",
      "a_build_from_another_cache_waits_for_the_held_inputs"]


def install(source,adapters,probes):
    code=(adapters/"resident.rs").read_text().rstrip()
    first=source.index("pub(super) fn compile_resident_with(")
    end=source.index("\n}",first)+2
    compile_body=source[first:end]
    source=source[:first]+source[end:]
    first=source.index("impl ResidentInputs {")
    end=source.index("\n}",first)+2
    hold=source[first:source.index("    #[cfg(test)]",first)]
    source=source[:first]+source[end:]
    pos=source.index("pub(super) struct ResidentInputs {")+len("pub(super) struct ResidentInputs {")
    source=source[:pos]+"\n    at_slots: crate::at_bridge::AtResidentInputs,"+source[pos:]
    old='let waiting = || eprintln!("resident inputs {key} are held by another build. Waiting.");'
    assert source.count(old)==1
    source=source.replace(old,'let waiting = || eprintln!("{}", at_resident_text(3, key));')
    if probes:
        hold=hold.replace("fn hold(","fn at_stock_hold(",1).replace("Ok(Self {","Ok(Self { at_slots: Default::default(),",1)
        code+="\n"+hold+"}\n"+compile_body.replace("fn compile_resident_with(","fn at_stock_compile_resident_with(",1).replace("ResidentInputs::hold(","ResidentInputs::at_stock_hold(",1)
        decision="    let first = at_resident_next(0, 1);"
        assert code.count(decision)==1
        code=code.replace(decision,'''    let first = if std::env::var_os("AT_SKIP_resident").is_some() { 0 } else { at_resident_next(0, 1) };
    let first = if std::env::var_os("AT_REPLACE_resident").is_some() { 0 } else { first };
    if std::env::var_os("AT_RETURN_RUST_compile_resident_with").is_some() {
        return at_stock_compile_resident_with(workspace, args, wrapper, key, work, cargo_home, waiting, export);
    }''')
    return source+"\n"+code+"\n"
