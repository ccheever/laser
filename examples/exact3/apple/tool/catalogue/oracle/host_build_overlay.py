"""Probe each host preparation entry before its first side effect."""
case="core_and_origin_archives_run_the_wrapper_snapshot"
entries={kind:(name,"device_inputs_tests.rs",case) for kind,name in [
    ("host_build","host_commands"),("device_build","device_cargo"),("metadata_build","host_recipes")
]}


def install(source,adapters,probes):
    body=(adapters/"host_build.rs").read_text()
    if "fn at_public_join(" not in source:
        body+="\n"+(adapters/"destinations.rs").read_text()
    start=source.index("pub(crate) fn device_cargo(")
    stop=source.index("/// The examples recipe",start)
    stock=source[start:stop]
    if probes:
        for kind,(name,_,_) in entries.items():
            a=stock.index("fn "+name+"(")
            b=stock.index("\n}",a)+2
            body+="\n"+stock[a:b].replace("fn "+name+"(","fn at_original_"+name+"(",1)
            arg={"host_commands":"workspace, target","host_recipes":"","device_cargo":"workspace, snapshots, args"}[name]
            i=body.index("    let mut phase = at_host_step(",body.index("fn "+name+"("))
            j=body.index("\n",i)
            first=body[i:j].split(" = ")[1][:-1]
            body=body[:i]+f'''    let mut phase = if std::env::var_os("AT_SKIP_{kind}").is_some() {{ 0 }} else {{ {first} }};
    if std::env::var_os("AT_REPLACE_{kind}").is_some() {{ phase = 0; }}
    if std::env::var_os("AT_RETURN_RUST_{name}").is_some() {{ return at_original_{name}({arg}); }}
    if phase == 0 {{ return Err("missing host request".into()); }}'''+body[j:]
        body+="\n"+stock[stock.index("const HOST_RECIPES:"):stock.index("pub(super) fn host_commands(")]
    return source[:start]+body+"\n"+source[stop:]
