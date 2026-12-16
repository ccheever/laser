"""Install only into the integration copy. Preserve the inline test bytes."""
from pathlib import Path
import hashlib, os, re, shutil

w=Path.cwd()
tree=w/'tree'
assert (tree/'.cli-scratch-copy').exists()
here=Path(__file__).parent
src=Path(os.environ['RUST_TREE'])/'contract/cli/src'
dst=tree/'contract/cli/src'
digest=hashlib.sha256((w/'libcli_k.rlib').read_bytes()).hexdigest()

def replace(name, extra='', marker=None):
    original=(src/name).read_bytes()
    tests=original[original.index(marker):] if marker else b''
    target=dst/name
    target.write_bytes((here/Path(name).name).read_bytes()+extra.encode()+f'\n// {digest}\n'.encode()+tests)
    assert target.read_bytes().endswith(tests)

text=re.search(r'CLI_JSON_HOLDS: Slice\[u8\]=b(".*")',(w/'json_types.lsrk').read_text())[1]
replace('declaration/json.rs',f'\npub(super) const HOLDS: &str = {text};\n',b'#[cfg(test)]')
replace('declaration/permissions.rs')
if 'pub mod files;' in (w/'link.rs').read_text():
    replace('declaration/files.rs',marker=b'#[cfg(all(test, unix))]')

def body(text, name, implementation):
    import re
    head = re.search(r'\bfn '+name+r'\([^{}]*?\{',text)
    assert head,name
    return text[:head.end()]+'\n    '+implementation+'\n'+text[text.index('\n}',head.end())+1:]

if 'pub mod reader;' in (w/'link.rs').read_text():
    shutil.copyfile(here/'trace.rs',dst/'pkg_trace.rs')
    shutil.copyfile(here/'reader.rs',dst/'pkg_adapter.rs')
    with (dst/'lib.rs').open('a') as f:
        print('\nmod pkg_adapter;\nmod pkg_trace;',file=f)
    dec=(src/'declaration.rs').read_text()
    shutil.copyfile(here/'types.rs',dst/'pkg_types.rs')
    with (dst/'lib.rs').open('a') as f:
        print('\nmod pkg_types;',file=f)
    dec=body(dec,'agent_words','crate::pkg_types::words(words)')
    dec=body(dec,'images_checked','crate::pkg_types::images(images)')
    dec=body(dec,'fields','crate::pkg_types::fields(map, span)')
    dec=body(dec,'type_expr','crate::pkg_types::type_expr(ty, span)')
    dec=body(dec,'shape_names','crate::pkg_types::shape_names(entry,interface)')
    dec=body(dec,'bare','crate::pkg_types::bare(ty)')
    dec=body(dec,'carries_bytes','crate::pkg_types::carries(ty,interface)')
    dec=dec.replace('let shapes = shapes(&json, span);','let shapes = crate::pkg_types::shapes(text.as_bytes(), span);')
    # keyed() is also used in substitute validation.
    dec=dec[:dec.index('fn shapes(')]+dec[dec.index('/// A shape declared as a record'):]
    dec=dec[:dec.index('/// A keyed shape')]+dec[dec.index('fn fields('):]
    (dst/'declaration.rs').write_text(dec)
    impl=(src/'declaration/implementation.rs').read_text()
    impl=body(impl,'group_members','crate::pkg_types::members(json,group)')
    impl=body(impl,'groups','crate::pkg_types::groups(json,file.modules.iter().map(|m|m.declared.as_str()))')
    (dst/'declaration/implementation.rs').write_text(impl)
    views=(src/'package_views.rs').read_text()
    views=body(views,'extension_of','crate::pkg_types::extension(package)')
    deps=views.index('    let json: Value = serde_json::from_str(&text).unwrap_or_default();',views.index('fn dependencies('))
    views=views[:deps]+'''    crate::pkg_adapter::names(2, text.as_bytes(), "")'''+views[views.index('\n}',deps):]
    start=views.index('        let json: Value =',views.index('fn standard_with('))
    views=views[:start]+'''        (crate::pkg_adapter::query(3, text.as_bytes(), tag).unwrap() == b"true")
'''+views[views.index('            .then(',start):]
    (dst/'package_views.rs').write_text(views)

if 'pub mod placed;' in (w/'link.rs').read_text():
    path=dst/'package_views.rs'
    code=path.read_text()
    start=code.index('pub(crate) fn placed(')
    stop=code.index('pub struct DeclarationError',start)
    path.write_text(code[:start]+(here/'placed.rs').read_text()+'\n'+code[stop:])

if 'pub mod reader;' in (w/'link.rs').read_text():
    path=dst/'declaration.rs'
    code=path.read_text()
    start=code.index('    let declared = json["name"]')
    stop=code.index('    let shapes = crate::pkg_types::shapes(',start)
    path.write_text(code[:start]+'''    crate::pkg_types::identity(&json,selected,matches!(origin,Origin::Pinned(_))).map_err(refuse)?;
'''+code[stop:])
    path=dst/'package_views.rs'
    code=path.read_text()
    start=code.index('            match out.get(&view.tag)')
    stop=code.index('\n        }\n    }\n    Ok(out)',start)
    path.write_text(code[:start]+'''            let prior = out.get(&view.tag).map(|p| p.package.as_str());
            let decision = crate::pkg_types::merge(&view.tag,prior,&view.package)
                .map_err(|message| DeclarationError {id:"bake-view-twice",message})?;
            match decision.as_bytes() {
                b"insert" => { out.insert(view.tag.clone(), view); }
                b"keep" => {}
                _ => panic!("invalid package decision"),
            }'''+code[stop:])

if 'pub mod providers;' in (w/'link.rs').read_text():
    shutil.copyfile(here/'providers.rs', dst/'pkg_providers.rs')
    with (dst/'lib.rs').open('a') as f:
        print('\nmod pkg_providers;',file=f)
    path=dst/'declaration/implementation.rs'
    code=path.read_text()
    start=code.index('    std::iter::once(".")',code.index('fn exported_owner('))
    stop=code.index('        .map(|key| format!',start)
    code=code[:start]+'    let key = '+code[start:stop].strip()+''';
    crate::pkg_providers::owner(name,key)'''+code[code.index('\n}',stop):]
    start=code.index('    for key in object(exports).keys()')
    end=code.index('        let file = root.join(target);',start)
    code=code[:start]+'''    let keys=crate::pkg_types::ordered(object(exports).keys().map(String::as_str));
    for key in &keys {
        let Some(target)=crate::pkg_providers::target(key,crate::resolve::export(exports,key))? else {
            continue;
        };
        let subpath=&key[2..];
'''+code[end:]
    code=code.replace('if implementation["kind"] == "implementation" {',
                      'if let Some(digest)=crate::pkg_providers::digest(implementation["kind"].as_str(),&text) {')
    code=code.replace('digest: crate::plan_digest(text.as_bytes()),','digest,')
    code=code.replace('    out.sort_by(|a, b| a.subpath.cmp(&b.subpath));\n','')
    assert 'sort_by' not in code and 'plan_digest' not in code
    path.write_text(code)

if 'pub mod typed;' in (w/'link.rs').read_text():
    path=dst/'declaration/schema.rs'
    code=(src/'declaration/schema.rs').read_text()
    start=code.index('    if json["schemaVersion"]')
    end=code.index('    let mut add =')
    code=code[:start]+'''    let (package,local)=crate::pkg_types::schema(json,digest,|entry,package,extension,request| {
        let mut module=super::module(entry,package,json,span)?;
        module.extension=extension;
        module.request=request;
        file.modules.push(module);
        Ok(())
    })?;
    let package=package.as_str();
'''+code[end:]
    start=code.index('    for op in json["operations"]')
    end=code.index('    if local {',start)
    code=code[:start]+code[end:]
    code=code.replace('format!("schema:{slice}:{digest}")','crate::pkg_types::request(slice,digest)')
    path.write_text(code)
