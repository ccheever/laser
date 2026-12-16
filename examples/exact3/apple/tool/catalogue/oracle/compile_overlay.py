"""Probe the decision before any stateful command or argument insertion."""
case="catalogue_local_compile_keeps_cargo_intermediates_inside_its_build"
entries={
    "force": ("force_build_directory", "catalogue_tests.rs", case),
    "compile": ("compile_archive", "catalogue_tests.rs", case),
}


def install(source, adapters, probes):
    body=(adapters/"compile.rs").read_text().rstrip()
    for name,_,_ in entries.values():
        signature="pub(super) fn "+name+"("
        start=source.index(signature)
        end=source.index("\n}",start)+2
        replacement=""
        if probes:
            replacement=source[start:end].replace("fn "+name+"(","fn at_stock_"+name+"(",1)
        source=source[:start]+replacement+source[end:]
    if probes:
        start='    let mut action = k::at_catalogue_compile(0, 0).expect("K archive start");'
        option='    let (at, option) = at_compile_option(&raw, &cuts, true);'
        assert body.count(start)==body.count(option)==1
        body=body.replace(start,'''    let mut action = if std::env::var_os("AT_SKIP_compile").is_some() { 0 } else {
        k::at_catalogue_compile(0, 0).expect("K archive start")
    };
    if std::env::var_os("AT_REPLACE_compile").is_some() { action = 0; }
    if std::env::var_os("AT_RETURN_RUST_compile_archive").is_some() {
        return at_stock_compile_archive(workspace, args, loader, jobs, wrapper_bytes);
    }''')
        body=body.replace(option,'''    let insertion = if std::env::var_os("AT_SKIP_force").is_some() { None } else {
        Some(at_compile_option(&raw, &cuts, true))
    };
    let insertion = if std::env::var_os("AT_REPLACE_force").is_some() { None } else { insertion };
    if std::env::var_os("AT_RETURN_RUST_force_build_directory").is_some() {
        return at_stock_force_build_directory(args, directory);
    }
    let Some((at, option)) = insertion else { return; };''')
    return source+"\n"+body+"\n"
