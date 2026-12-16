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
    shutil.copyfile(here/'reader.rs',dst/'pkg_adapter.rs')
    with (dst/'lib.rs').open('a') as f:
        print('\nmod pkg_adapter;',file=f)
    dec=(src/'declaration.rs').read_text()
    dec=body(dec,'agent_words','crate::pkg_adapter::query(0, words.to_string().as_bytes(), "").map(|v| String::from_utf8(v).unwrap())')
    dec=body(dec,'images_checked','crate::pkg_adapter::query(1, &serde_json::to_vec(images).unwrap(), "").map(|_| ())')
    (dst/'declaration.rs').write_text(dec)
    impl=(src/'declaration/implementation.rs').read_text()
    impl=body(impl,'group_members','crate::pkg_adapter::names(4, json.to_string().as_bytes(), group)')
    impl=body(impl,'groups','''let names = file.modules.iter().map(|m| &m.declared).collect::<Vec<_>>();
    crate::pkg_adapter::query(5, json.to_string().as_bytes(), &serde_json::to_string(&names).unwrap()).map(|_| ())''')
    (dst/'declaration/implementation.rs').write_text(impl)
    views=(src/'package_views.rs').read_text()
    views=body(views,'extension_of','String::from_utf8(crate::pkg_adapter::query(7, &serde_json::to_vec(package).unwrap(), "").unwrap()).unwrap()')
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
    stop=code.index('    let shapes = shapes(',start)
    path.write_text(code[:start]+'''    let identity = serde_json::json!([{"name":json["name"],"kind":json["kind"]},
        selected,matches!(origin, Origin::Pinned(_))]);
    crate::pkg_adapter::query(8, identity.to_string().as_bytes(), "").map_err(refuse)?;
'''+code[stop:])
    path=dst/'package_views.rs'
    code=path.read_text()
    start=code.index('            match out.get(&view.tag)')
    stop=code.index('\n        }\n    }\n    Ok(out)',start)
    path.write_text(code[:start]+'''            let prior = out.get(&view.tag).map(|p| &p.package);
            let input = serde_json::json!([view.tag, prior, view.package]);
            let decision = crate::pkg_adapter::query(9, input.to_string().as_bytes(), "")
                .map_err(|message| DeclarationError {id:"bake-view-twice",message})?;
            match decision.as_slice() {
                b"insert" => { out.insert(view.tag.clone(), view); }
                b"keep" => {}
                _ => panic!("invalid package decision"),
            }'''+code[stop:])
