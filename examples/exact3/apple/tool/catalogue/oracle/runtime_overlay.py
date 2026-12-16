"""Replace direct recipe helper calls and control the process loader in K."""
compile_case="catalogue_local_compile_keeps_cargo_intermediates_inside_its_build"
entries={key:(name,"catalogue_tests.rs",case) for key,name,case in [
    ("runtime","run_catalogue_command",compile_case),
    ("runtime_flag","flag",compile_case),
    ("runtime_names","names","the_tier_admits_a_declared_reader_and_the_catalogue_s_own_publisher"),
    ("runtime_configs","recipe_configs","catalogue_refuses_response_files_and_external_build_directories"),
]}
entries["runtime_flag"]=("flag","catalogue_recipe_runner_tests.rs","independent_recipe_targets_share_the_cargo_job_bound")


def install(source,adapters,probes):
    body=(adapters/"runtime.rs").read_text()
    for name in ["names","flag<'a>","cargo_options_end","recipe_configs","archive_directory",
                 "archive_path","package","recipe_target","run_catalogue_command","read"]:
        indent="    " if name=="read" else ""
        sig=indent+"fn "+name+"("
        if name=="read":sig+="&self, simulator:"
        i=source.index(sig)
        j=source.index("\n"+indent+"}",i)+len(indent)+2
        old=source[i:j]
        source=source[:i]+source[j:]
        if probes and name.split("<")[0] in {v[0] for v in entries.values()}:
            body+="\n"+old.replace("fn "+name+"(","fn at_original_"+name+"(",1)
    if not probes:
        # The joined recipe runner gets the directory from at_catalogue_entries.
        start=source.index("impl Entry {")
        end=source.index("\n}",start)+2
        source=source[:start]+source[end:]
    if "fn at_tier_error(" not in source:
        body+="\n"+(adapters/"tier.rs").read_text().split("fn at_tier_stamp(")[0]
    if "fn at_catalogue_label_bytes(" not in source:
        body+="\n"+(adapters/"select.rs").read_text().split("fn directory(")[0]
    if "fn at_publish_flag(" not in source:
        code=(adapters/"publisher.rs").read_text()
        body+="\n"+code[code.index("fn at_publish_flag("):code.index("#[allow(")]
    if probes:
        body+="\n"+(adapters/"compile.rs").read_text().split("pub(super) fn force_build_directory(")[0]
        for kind,anchor,original,refusal in [
            ("runtime","    let n = crate::at_bridge::at_runtime_loader","at_original_run_catalogue_command(workspace, command, program, args, paths)",'Err("missing loader".into())'),
            ("runtime_flag","    let i = crate::at_bridge::at_runtime_flag","at_original_flag(args, name)","None"),
            ("runtime_names","    let values = LABELS[","at_original_names(simulator)",'("", "", "")'),
            ("runtime_configs","    let (cuts, words) = at_runtime_fields(args);","at_original_recipe_configs(args).collect::<Vec<_>>().into_iter()","Vec::new().into_iter()")
        ]:
            assert body.count(anchor)==1
            i=body.index(anchor)
            j=body.index("\n",i)
            body=body[:i]+f'''    let stock = std::env::var_os("AT_RETURN_RUST_{entries[kind][0]}").is_some();
    if std::env::var_os("AT_SKIP_{kind}").is_some() {{
        return if stock {{ {original} }} else {{ {refusal} }};
    }}
'''+body[i:j]+f'''
    if stock {{ return {original}; }}
    if std::env::var_os("AT_REPLACE_{kind}").is_some() {{ return {refusal}; }}'''+body[j:]
    return source+"\n"+body+"\n"
