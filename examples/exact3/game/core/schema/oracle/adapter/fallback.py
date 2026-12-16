"""Install call-and-discard faults in the effects build only.

Take the original bodies from the pinned Rust tree. Select one fallback
per process after corrupting that entry's first real K return. Restore
the ordinary overlay before compiling any of the upstream suites.
"""
from contextlib import contextmanager
import os
from pathlib import Path


def bounds(source, signature, indent=4):
    start = source.index('{', source.index(signature))+1
    return start, source.index('\n'+' '*indent+'}', start)


@contextmanager
def fallbacks(game, entries):
    reference = Path(os.environ["RUST_TREE"])/"game/core/src"
    src = game/"core/src"
    files = ("engine.rs","registry.rs","sim.rs","hier.rs","resources.rs","lib.rs")
    original = {name:(src/name).read_text() for name in files}
    patches = dict(original)
    covered = set()

    def selected(name):
        covered.add(name)
        return 'crate::schema_discard("'+name+'")'

    def insert(file, needle, replacement):
        assert patches[file].count(needle)==1,needle
        patches[file]=patches[file].replace(needle,replacement)

    def wrap(file, sig, name, kind="", edit=lambda s:s, indent=4):
        source = (reference/file).read_text()
        i,j = bounds(source,sig,indent)
        stock = source[i:j]
        current = patches[file]
        a,b = bounds(current,sig,indent)
        body = current[a:b]
        guard = selected(name)
        if name=="gc_schema_kinds":
            guard+=" || "+selected("gc_schema_columns")
        if name=="gc_engine_marks_changed":
            guard+=" || "+selected("gc_engine_window")
        if kind=="iterator":
            # Force both lazy iterators before choosing the observable one.
            new = f'''
        let k = {{ {body} }}.collect::<Vec<_>>();
        if {guard} {{ return {{ {stock} }}.collect::<Vec<_>>().into_iter(); }}
        k.into_iter()'''
        elif kind=="insert":
            marker,prelude=edit(body)
            assert body.count(marker)==1, marker
            new=body.replace(marker,prelude+f'if {guard} {{ {stock} }} else {{ {marker} }}')
        else:
            if kind=="schema":
                stock=stock.replace("Ok(Schema {","Ok(Schema { wire: WireLists::lists(&registration.lists),")
                guard += ' || '+selected('gc_schema_resource_slot')
            candidate = edit(body)
            new = f'''
        if {guard} {{
            let _ = (|| {kind if kind.startswith('->') else ''} {{ {candidate} }})();
            {stock}
        }} else {{
            {body}
        }}'''
        patches[file] = current[:a]+new+current[b:]

    patches["lib.rs"] += '''
fn schema_discard(name: &str) -> bool {
    if std::env::var("SCHEMA_DISCARD").as_deref() != Ok(name) { return false; }
    eprintln!("[schema-discard {name}]");
    true
}
'''
    r="registry.rs"
    wrap(r,'pub fn new() -> Self','gc_registration_new')
    wrap(r,'pub fn list(','gc_registration_append',edit=lambda s:s.replace('self.append','self.clone().append'))
    wrap(r,'pub fn hz(','gc_registration_settings',edit=lambda s:s.replace('self.settings','self.clone().settings'))
    wrap(r,'pub fn supplied_ids(','gc_registration_supplied_ids','iterator')
    wrap(r,'pub fn saved_column(','gc_registration_saved_slot')
    wrap(r,'pub fn new(registration:', 'gc_schema_new','schema',lambda s:s.replace('resolve(registration)','resolve(registration.clone())'))
    wrap(r,'pub fn owner(','gc_schema_owner')
    wrap(r,'pub fn name(&self, id:', 'gc_schema_name')
    wrap(r,'pub fn has_cue(','gc_schema_has_cue')
    wrap(r,'pub fn kinds(','gc_schema_kinds','-> Vec<(ListId, Vec<Kind>)>')
    wrap(r,'pub(crate) fn check_layouts(','gc_schema_check_layouts','-> Result<(), SimError>',
         lambda s:s.replace('vec![args]','vec![args.clone()]'))
    wrap(r,'fn fmt(&self, f:', 'gc_schema_message','insert',
         lambda s:('f.write_str(std::str::from_utf8(bytes).map_err(|_| fmt::Error)?)',''))
    # read_rows already has an independent throwaway writer in the overlay.
    insert(r,'std::env::var_os("SCHEMA_TEST_DISCARD_ROWS").is_some()',selected("gc_registration_plan_rows")+" || "+selected("gc_schema_kind"))
    e="engine.rs"
    wrap(e,'pub fn changed<C:', 'gc_engine_marks_changed','iterator')
    wrap(e,'pub fn changed_pages<C:', 'gc_engine_marks_changed_pages','iterator')
    wrap(e,'pub(crate) fn activity(', 'gc_engine_activity_step')
    wrap(e,'fn checkpoint_cost(&self) -> crate::Cost', 'gc_engine_derived_capability_invalidate')
    # Both write admission and denial can panic. Catch only the discarded
    # candidate and then run the original door, including its panic text.
    a,b=bounds(patches[e],"fn owned<C:",0)
    stock=(reference/e).read_text()
    i,j=bounds(stock,"fn owned<C:",0)
    guard=selected("gc_engine_write")+' || '+selected("gc_engine_denial")
    body=patches[e][a:b]
    patches[e]=patches[e][:a]+f'''
    if {guard} {{
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {{ {body} }}));
        {stock[i:j]}
    }} else {{ {body} }}'''+patches[e][b:]

    insert('sim.rs','return Ok(schema_value!(Rc, tag, bits));',
           'if !'+selected('gc_schema_decode_args')+' { return Ok(schema_value!(Rc, tag, bits)); }')
    insert('sim.rs','Some(tag) => schema_encode_scalar(tag, args::<G>(a), w),',
           'Some(tag) if '+selected('gc_schema_encode_args')+''' => {
                schema_encode_scalar(tag, args::<G>(a), &mut Writer::new());
                args::<G>(a).encode(w)
            },
            Some(tag) => schema_encode_scalar(tag, args::<G>(a), w),''')
    # Return to the original registered callback before publishing any cell.
    insert('hier.rs','for cell in dst[..count * 2].chunks_exact(2) {',
           'if '+selected('gc_schema_rebuild')+' { return false; }\n    for cell in dst[..count * 2].chunks_exact(2) {')
    stock=(reference/'resources.rs').read_text()
    old_plan=stock[stock.index('        if content && !rehash {',stock.index('pub fn hash(')):stock.index('        scratch.clear();',stock.index('pub fn hash('))]
    insert('resources.rs','        match plan.action {',
           '        if '+selected('gc_resource_hash_plan')+' {\n'+old_plan+'        } else { match plan.action {')
    insert('resources.rs','            _ => unreachable!(),\n        }\n        scratch.clear();',
           '            _ => unreachable!(),\n        }}\n        scratch.clear();')
    h=stock[stock.index('let mut hash = Hasher::new();'):stock.index('        store\n',stock.index('let mut hash = Hasher::new();'))]
    insert('resources.rs','cell.set(Some(digest));\n        digest',
           'let digest = if '+selected('gc_engine_resource_chunk')+' { use crate::data::Hasher; '+h+'hash.finish() } else { digest };\n        cell.set(Some(digest));\n        digest')
    insert('lib.rs','crate::gc::gc_schema_resource_value(kind, R::ID, true, value.as_ref(), u32::MAX, dst).unwrap()',
           '''let result=crate::gc::gc_schema_resource_value(kind, R::ID, true, value.as_ref(), u32::MAX, dst).unwrap();
    if !'''+selected('gc_schema_resource_value')+''' { return result; }
    let erased: &dyn AnyResource = value;
    dst.copy_from_slice(erased.as_any().downcast_ref::<R>().unwrap().as_ref());
    true''')
    insert('lib.rs','crate::gc::gc_engine_fetch(i,i+1,rows,bytes.len() as u32,id,mask,bytes,dst).unwrap()',
           'let n=crate::gc::gc_engine_fetch(i,i+1,rows,bytes.len() as u32,id,mask,bytes,dst).unwrap();'
           +' if '+selected('gc_engine_fetch')+' { dst.copy_from_slice(bytes); return 1; } n')
    assert covered==set(entries),covered.symmetric_difference(entries)
    try:
        for name,value in patches.items():
            (src/name).write_text(value)
        yield
    finally:
        for name,value in original.items():
            (src/name).write_text(value)
