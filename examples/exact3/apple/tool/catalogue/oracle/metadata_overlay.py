"""Probe the metadata parser separately from recipe construction."""
case="core_and_origin_archives_run_the_wrapper_snapshot"
entries={"metadata":("at_host_target","device_inputs_tests.rs",case)}


def install(source,adapters,probes):
    body=(adapters/"metadata.rs").read_text()
    if probes:
        before='''    let metadata: serde_json::Value =
        serde_json::from_str(&run("cargo", &metadata)?).map_err(|e| e.to_string())?;
    let target = metadata["target_directory"].as_str();'''
        after='''    let target_owned = at_host_target(&run("cargo", &metadata)?)?;
    let target = target_owned.as_deref();'''
        first=body.index("        let reply = ")
        end=body.index("        match reply",first)
        call=body[first:end].split(" = ",1)[1].strip().removesuffix(";")
        body=body[:first]+'''        let reply = if std::env::var_os("AT_SKIP_metadata").is_some() { 1 } else {
            '''+call+'''
        };
        let reply = if std::env::var_os("AT_REPLACE_metadata").is_some() { 1 } else { reply };
        if std::env::var_os("AT_RETURN_RUST_at_host_target").is_some() {
            let metadata: serde_json::Value = serde_json::from_str(data).map_err(|e| e.to_string())?;
            return Ok(metadata["target_directory"].as_str().map(str::to_owned));
        }
'''+body[end:]
    else:
        before='''                let value: serde_json::Value = serde_json::from_str(output.as_ref().unwrap())
                    .map_err(|e| e.to_string())?;
                metadata = value["target_directory"].as_str().map(str::to_owned);'''
        after='''                metadata = at_host_target(output.as_ref().unwrap())?;'''
    assert source.count(before)==1
    return source.replace(before,after)+"\n"+body+"\n"
