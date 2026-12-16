"""Install only the covered entry paths. Leave test modules byte-identical."""
import re
from pathlib import Path
here=Path(__file__).parent
lower=here.parents[2]

def replace(text,start,end,body):
    at=text.index(start)
    return text[:at]+body+text[text.index(end,at):]

def install(root):
    cx=root/'cx.rs'
    cx.write_text(cx.read_text().split('impl LowerCx {')[0]+(here/'cx.rs').read_text())
    lib=root/'lib.rs'
    text=lib.read_text().replace('    theme::packages::band(line)','''    let band=cl_ffi::cl_package_line(line).unwrap();
    (band!=u64::MAX).then_some(((band>>32) as usize,band as u32))''')
    lib.write_text(text+'\nmod lower_fold_graph;\n')
    entry=root/'entry.rs'
    text=entry.read_text()
    for key in ['defs','frames']:
        head=f'pub const fn compiles_{key}(self) -> bool {{'
        text=replace(text,head,'\n    }',head.replace('const ','')+f'\n        cl_ffi::cl_component_tier_compiles_{key}(self as u32).unwrap()')
    text=replace(text,'fn check_no_typed_holes(','/// Lower, reporting','')
    text=replace(text,'    if capture.is_mapped() &&','    let full_expanded_owned;', '''    gate(&[],capture.is_mapped(),!checked.expanded.instances.is_empty(),checked.expanded.root.span)?;
''')
    pack=(lower/'oracle/adapter/error.rs').read_text().split('pub(crate) fn pack(')[1].split('fn select(')[0]
    text=replace(text,'fn finish_lower_result(','/// The output of compiling','fn pack('+pack+(here/'entry.rs').read_text())
    entry.write_text(policy(text))
    styles=lower/'styles/oracle/adapter'
    from growth import project
    (root/'lower_fold_graph.rs').write_text(project((styles/'fold_graph.rs').read_text()))
    # Keep every other keyframe operation unchanged, including private
    # budget injection and its tests. Replace only the constant body.
    bridge=project((styles/'fold.rs').read_text().split("pub(crate) fn constant_template")[0])
    bridge=bridge.replace('#[cfg(test)]\nuse exact_plan::strings::MAX_STRING;', 'use super::Limit;')
    key=root/'keyframes.rs'
    text=replace(key.read_text(),'pub(crate) fn constant(', '/// Fold a constant template',
                 'pub(crate) use via_k::constant;\nmod via_k {\n'+bridge+'}\n')
    key.write_text(text)
    text=lib.read_text()
    text=replace(text,'        let below = match step.rows {','        let row_depth =', '''        let next=cl_ffi::cl_entry_child(self.row_depth,step.rows,
            parent_tag.unwrap_or_default().as_bytes(),step.tag.as_bytes()).unwrap();
        assert_ne!(next,u32::MAX);
        let below=next as u8;
''')
    lib.write_text(text.replace('parent_tag == Some("dl") && tables::is_div(step.tag)','next & 256 != 0'))
    maps(root)
    capture(root)
    return sorted(set(re.findall(r'cl_ffi::(cl_\w+)\(', '\n'.join(f.read_text() for f in root.glob('*.rs')))))

def policy(text):
    text=replace(text,'    let compile_components = tier.compiles_defs();','    let mut cx =','')
    text=text.replace('    let full_expanded_owned;', '''    let flags=cl_ffi::cl_entry_prepare(tier as u32, cx.stop.map_or(u32::MAX, |s| s as u32),
        !checked.expanded.unexpanded.is_empty(),asset_root.is_some(),origin.is_some(),
        capture==CaptureSites::Verification).unwrap();
    assert_ne!(flags,u32::MAX);
    let full_expanded_owned;''')
    text=text.replace('!compile_components && !checked.expanded.unexpanded.is_empty()', 'flags & 1 != 0')
    text=text.replace('!cx.stops_at_retention()', 'flags & 2 != 0')
    text=text.replace('compile_components && origin.is_none()', 'flags & 4 != 0')
    text=text.replace('capture != CaptureSites::Verification,','flags & 8 != 0,')
    text=text.replace('tier.compiles_frames(),','flags & 16 != 0,')
    text=text.replace('    let fallback_checked;', '''    let repeat=cl_ffi::cl_entry_revisit(selective.is_some(), !full_ex.unexpanded.is_empty(),
        !var_tokens.carried_rows().is_empty(),needs_chrome,needs_a11y).unwrap();
    assert_ne!(repeat,u32::MAX);
    let fallback_checked;''')
    a,b=text.split('    let fallback_ex;')
    b=b.replace('selective.is_none() && !full_ex.unexpanded.is_empty()', 'repeat & 1 != 0')
    b=b.replace('!var_tokens.carried_rows().is_empty()', 'repeat & 2 != 0')
    b=b.replace('if needs_chrome {','if repeat & 4 != 0 {')
    b=b.replace('if needs_a11y {','if repeat & 8 != 0 {')
    return a+'    let fallback_ex;'+b

def maps(root):
    (root/'entry_memo.rs').write_text((here/'memo.rs').read_text())
    for name in ['lib','asserts','tagged_enums']:
        p=root/(name+'.rs')
        s=p.read_text()
        if name=='lib':
            s=s.replace('    pub ty_ids: BTreeMap<String, TypesId>,\n','')
            s=s.replace("fixed: BTreeMap<(bool, &'static str), Code>,","memo: crate::entry_memo::Memo,")
            s=replace(s,'    fn fixed(', '    pub(crate) fn expr_code(', (here/'fixed.rs').read_text())
            s+='\nmod entry_memo;\n'
        s=s.replace('        ty_ids: BTreeMap::new(),\n','').replace('fixed: BTreeMap::new(),','memo: Default::default(),')
        s=re.sub(r'\.ty_ids.get\(name\) \{(\s+)return Ok\(\*id\)',r'.memo.ty(name) {\1return Ok(id)',s)
        s=re.sub(r'\.ty_ids.insert\(name\.(clone|to_owned)\(\), id\)', '.memo.remember_type(name, id)',s)
        assert 'ty_ids' not in s and 'self.fixed.get' not in s
        p.write_text(s)
    for name in ['lib','asserts','static_data']:
        p=root/(name+'.rs')
        s=p.read_text()
        s=s.replace('static_data_derives: BTreeMap<String, exact_plan::DerivesId>', 'static_data_derives: crate::entry_memo::Memo')
        s=s.replace('canvas_targets: std::collections::BTreeSet<String>', 'canvas_targets: crate::entry_memo::Memo')
        s=s.replace('static_data_derives: BTreeMap::new()', 'static_data_derives: Default::default()')
        s=s.replace('Some(&id) = self.static_data_derives.get(name)', 'Some(id) = self.static_data_derives.derive(name)')
        s=s.replace('self.static_data_derives.insert(name.to_owned(), id)', 'self.static_data_derives.put(2, name, id.0 as u64)')
        p.write_text(s)

def capture(root):
    (root/'entry_capture.rs').write_text((here/'capture.rs').read_text())
    with (root/'lib.rs').open('a') as f: f.write('\nmod entry_capture;\n')
    cx=root/'cx.rs'
    code=cx.read_text().replace('icon_paths: Option<Vec<std::path::PathBuf>>','icon_paths: Option<crate::entry_capture::Capture>')
    code=code.replace('pub candidates: Vec<(String, bool)>','pub candidates: crate::entry_capture::Capture')
    cx.write_text(code)
    icons=root/'icons.rs'
    icons.write_text(icons.read_text().replace('paths: Option<&mut Vec<std::path::PathBuf>>',
                                              'paths: Option<&mut crate::entry_capture::Capture>'))
