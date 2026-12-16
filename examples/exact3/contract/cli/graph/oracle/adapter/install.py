"""Install bindings into the scratch copy only."""
from pathlib import Path
import hashlib
from cases import tree
from group_runner import work, run, rust, oracle

src = tree/'contract/cli/src'
adapter = oracle/'adapter'


def replace(path, start, stop, body):
    dest = src/path
    text = dest.read_text()
    a = text.index(start)
    b = text.index(stop, a)
    dest.write_text(text[:a]+body+text[b:])


def bindings(modules):
    link = []
    args = []
    for module in modules:
        link.append(f'#[path = "abi/{module}.rs"] pub mod {module};')
        args.extend(['-l','static='+module])
    (work/'link.rs').write_text('\n'.join(link))
    run(3,'link',['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib',
                  '-O','link.rs','-L','native=.',*args,'-o','libcli_k.rlib'])
    return hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()


def install(modules):
    digest = bindings(modules)
    for path in ['sources.rs','sources/data.rs','sources/load.rs','sources/static_data.rs','sources/tail.rs']:
        assert (src/path).read_bytes()==(rust/'contract/cli/src'/path).read_bytes()
    replace('sources.rs', '    let named = manifest.and_then(', '\n}', '''
    let named = manifest.and_then(|m| m.get("forma")?.as_str()).map(|s|dir.join(s));
    let beside = dir.join("app.forma");
    let app = root.file_name()==Some("app.contract".as_ref());
    let probe = named.is_none() && app;
    let exists = probe && beside.is_file();
    let overlay = probe && !exists && cx.has_design_overlay(&beside);
    match cli_k::sources::cli_design_path_in(true, if named.is_some(){0}else{u32::MAX},app,exists,overlay,1).unwrap() {
        0 => named, 1 => Some(beside), _ => None
    }''')
    replace('sources.rs', '    let declared = |key: &str|', '\n}', '''
    let count = |key: &str| match &manifest[key] {
        serde_json::Value::Array(a) => a.len(),
        serde_json::Value::Object(o) => o.len(),
        _ => 0,
    };
    let ts = dir.join("app.ts").is_file();
    let cargo = !ts && dir.join("data/Cargo.toml").is_file();
    cli_k::sources::cli_code_beside(ts,cargo,u32::from(count("modules")!=0),u32::from(count("hatches")!=0)).unwrap()''')
    replace('sources.rs','        let faces = |font:', '        macro_rules! all', (adapter/'media.rs').read_text())
    with (src/'sources.rs').open('a') as out:
        out.write(f'\n// K archive {digest}\n')
    path = 'sources/static_data.rs'
    replace(path, '    if let Some(d) = file.data_decls().iter().find(', '\n        return Err(CompileError', '''
    let flags: Vec<_> = file.data_decls().iter().map(|d| u8::from(d.inline_expr.is_some())).collect();
    let i = cli_k::static_data::cli_check_text_data_decls(&flags).unwrap();
    if let Some(d) = file.data_decls().get(i as usize) {''')
    replace(path,'        if !(spec.starts_with','            return Err(name_error(\n                "data-path-invalid"', '''
        let kind = cli_k::static_data::cli_graph_spec(spec.as_bytes()).unwrap();
        if kind == 3 {
''')
    replace(path,'        let format = match Path::new(spec)', '            _ => {', '''
        let format = match kind {
            1 => StaticDataFormat::Json,
            2 => StaticDataFormat::Text,
''')
    replace(path,'        let canonical_format = match key.extension()', '            _ => {', '''
        let canonical_format = match cli_k::static_data::cli_graph_extension(key.as_os_str().as_encoded_bytes()).unwrap() {
            1 => StaticDataFormat::Json,
            2 => StaticDataFormat::Text,
''')
    replace(path,'                    if limit < MAX_STATIC_DATA_BYTES {','\n                        format!', '''
                    if cli_k::static_data::cli_graph_data_size(limit as u64,limit as u64+1).unwrap()==9 {''')
    replace('sources/load.rs','    crate::plan_digest(text.as_bytes())','\n}', '''
    let mut bytes = vec![0; 64];
    let written = cli_k::load::cli_graph_digest(text.as_bytes(),&mut bytes).unwrap();
    assert_eq!(written,64);
    String::from_utf8(bytes).unwrap()''')
    replace('sources/data.rs','    let mut candidates: Vec<String>', '\n}', '''
    let mut dst = vec![0; text.len()+10];
    for index in 0.. {
        let n = cli_k::data::cli_graph_ts_candidate(text.as_bytes(),index,&mut dst).unwrap();
        if n == -4 {return None}
        let path=PathBuf::from(std::str::from_utf8(&dst[..usize::try_from(n).unwrap()]).unwrap());
        if path.is_file() {return Some(path)}
    }
    unreachable!()''')
    replace('sources/data.rs','        if name.starts_with("local/") {', '        Ok(())', (adapter/'bindings.rs').read_text())
    replace('sources/tail.rs','        let mut tables: Vec<PathBuf>', '        sources.extend(tables.into_iter()', (adapter/'tables.rs').read_text())
    replace(path,'        let mut loaded_cache:', '        for index in 0..unit_count',
            '        let mut loaded_cache = GraphDataLeases::default();\n')
    replace(path,'        cache: &mut std::collections::HashMap', '\n    ) -> Result<LoadedDataFile',
            '        cache: &mut GraphDataLeases,')
    replace(path,'        if let Some(existing) = cache.get(&key)', '            if existing.format', '''
        if let Some(id) = cache.slot(&key,false) {
            let existing=&cache.payloads[id];
''')
    replace(path,'        cache.insert(key, loaded.clone());', '        Ok(loaded)', '''
        assert_eq!(cache.slot(&key,true),Some(cache.payloads.len()));
        cache.payloads.push(loaded.clone());
''')
    with (src/path).open('a') as out:
        out.write('\n'+(adapter/'ledger.rs').read_text())
    replace('sources/load.rs','    message.replace(', '\n}', (adapter/'redact.rs').read_text())
