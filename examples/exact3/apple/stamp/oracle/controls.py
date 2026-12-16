"""Stock-answer controls compiled only in a temporary copy of the adapter."""
from pathlib import Path
import os
import re
import shutil


def variants(work):
    target=work/'fallback'
    if target.exists():
        shutil.rmtree(target)
    shutil.copytree(work/'overlay/apple/stamp/src',target)
    original=Path(os.environ['RUST_TREE'])/'apple/stamp/src'
    with (target/'lib.rs').open('a') as out:
        out.write('''
extern crate exact_apple_stamp as stock;
fn replace_entry(entry: &str) -> bool {
    static ENTRY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ENTRY.get_or_init(|| std::env::var("AST_REPLACE").unwrap_or_default()) == entry
}
''')
    cases=[]

    def inject(module, entry, route, answer, at=None):
        path=target/(module+'.rs')
        source=path.read_text()
        if at:
            assert source.count(at)==1,at
            start=source.index(at)
        else:
            match,=re.finditer(r'\bfn '+entry+r'\b[^{]*\{',source)
            start=match.end()
        key=module+'::'+entry
        # Each alternate body returns before the K call. The regular
        # artifact never contains this switch or links the original.
        body='\nif crate::replace_entry("'+key+'") {\n'+answer+'\n}\n'
        path.write_text(source[:start]+body+source[start:])
        cases.append((path.name,key,route))

    fs='fs_confined'
    for name,args,route in [
        ('clean_relative','rel','ast_clean'),
        ('join_confined','root,rel','ast_prefix'),
        ('read_no_follow','path','ast_io/read/start'),
        ('write_file_mode','path,bytes,exec','ast_io/write/start'),
        ('copy_dir_confined','from,to,forbid_code_signature','ast_walk/copy/start'),
        ('dir_bytes','dir','ast_sizes'),
    ]:
        inject(fs,name,route,f'return crate::stock::fs_confined::{name}({args}).map_err(|e| StampError::new(e.code,e.message));')
    inject(fs,'sorted_entries','ast_sort/entries','''
        let mut entries=entries;
        entries.sort_by_key(|e|e.file_name());
        return Ok(entries);''',at='    Ok(ordered_with(')
    # Retain the K sum, the walk and raw entry sorting in this narrower fault.
    inject(fs,'relative_order','ast_sort_paths','''
        let mut rows = walk(dir, None, false)?;
        rows.sort_by(|a,b|a.0.cmp(&b.0));
        return Ok((ast::ast_sizes(&rows.iter().map(|r|r.1).collect::<Vec<_>>()).unwrap(),rows));''',
        at='    let rows = ordered_with(')

    for name,args,route in [
        ('has_gesture','plan,node','ast_dataset'),
        ('presentation_style','plan,b,gesture','ast_presentation'),
    ]:
        inject('gesture',name,route,f'return crate::stock::gesture::{name}({args});')
    source=(original/'gesture.rs').read_text()
    bridge=source[source.index('pub fn needs_gesture_bridge'):source.index('/// Gesture nodes')]
    inject('gesture','needs_gesture_bridge','ast_bridge',
           'use exact_plan::{BindingKind,EventKind};\nreturn (|| {'+bridge.split('{',1)[1].rsplit('}',1)[0]+'})();')

    mi='manifest_impact'
    for name,scope in [('top_level','root'),('app_key','app'),('host_platform','platform'),('host_ios_key','ios')]:
        inject(mi,name,'ast_impact/'+scope,
               f'return crate::stock::manifest_impact::{name}(key).map(|v| VALUES[v as usize]);')
    inject(mi,'serialize','ast_impact_index/encode','''
        use crate::stock::manifest_impact::ManifestImpact::*;
        return [StampPlist,StampEntitlements,StampPayload,NativeBinary,MetadataOnly,Scoped]
            [*self as usize].serialize(out);''')
    # Audit D. The sibling serializer must still reach its K index call.
    inject(mi,'visit_u64','ast_impact_index/decode','''
        return if i < 6 { Ok(VALUES[i as usize]) } else {
            Err(E::invalid_value(serde::de::Unexpected::Unsigned(i), &"variant index 0 <= i < 6"))
        };''')
    # Audit E. Keep the same unknown-variant diagnostics as the derive.
    inject(mi,'visit_bytes','ast_annotation','''
        return IMPACT_NAMES.iter().position(|name| name.as_bytes()==s)
            .map(|index| VALUES[index])
            .ok_or_else(||E::unknown_variant(&String::from_utf8_lossy(s),&IMPACT_NAMES));''')
    inject(mi,'deserialize','ast_impact_index/decode','''
        return crate::stock::manifest_impact::ManifestImpact::deserialize(d)
            .map(|v| VALUES[v as usize]);''', at='        d.deserialize_enum(')

    # A newly ported public function must get a stock-answer control too.
    for module in [fs,'gesture',mi]:
        functions=set(re.findall(r'^pub fn (\w+)',(target/(module+'.rs')).read_text(),re.M))
        controls={key.split('::')[1] for _,key,_ in cases if key.startswith(module+'::')}
        assert not functions-controls,(module,functions-controls)
    return target,cases
