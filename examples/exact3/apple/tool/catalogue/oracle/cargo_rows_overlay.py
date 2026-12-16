"""Replace Cargo record selection with the streaming K reader."""
case="a_changed_device_wrapper_rebuilds_through_the_snapshot_launcher"
entries={"cargo_rows":("cargo_messages","device_inputs_tests.rs",case)}


def install(source,adapters,probes):
    first=source.index("pub(super) fn cargo_messages(")
    end=source.index("\n}",first)+2
    body=(adapters/"cargo_rows.rs").read_text()
    if probes:
        old=source[first:end].replace("fn cargo_messages(","fn at_original_messages(",1)
        pos=body.index("        let action = crate::at_bridge::at_cargo_row(")
        stop=body.index("\n",pos)
        body=body[:pos]+'''        if std::env::var_os("AT_SKIP_cargo_rows").is_some() { return None; }
'''+body[pos:stop]+'''
        if std::env::var_os("AT_REPLACE_cargo_rows").is_some() { return None; }'''+body[stop:]
        body=body.replace("fn cargo_messages(","fn at_linked_messages(",1)
        body+="\n"+old+'''
pub(super) fn cargo_messages(output: &str) -> impl Iterator<Item = serde_json::Value> + '_ {
    let rows = at_linked_messages(output).collect::<Vec<_>>();
    if std::env::var_os("AT_RETURN_RUST_cargo_messages").is_some() {
        return at_original_messages(output).collect::<Vec<_>>().into_iter();
    }
    rows.into_iter()
}
'''
    return source[:first]+body+source[end:]
