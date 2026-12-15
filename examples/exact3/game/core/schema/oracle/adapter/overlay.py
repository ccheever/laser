"""Install the K bindings only into a disposable Cargo tree."""
from pathlib import Path
import shutil
import sys
import os

here = Path(__file__).resolve().parent
reference = Path(os.environ["RUST_TREE"])
copy = Path.cwd()/'integrated'
shutil.copytree(reference, copy, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
src = copy/'game/core/src'
with (src/'lib.rs').open('a') as f:
    f.write("""
#[allow(unsafe_code, unused_imports, dead_code)]
mod gc {
    #[link(name = "schema", kind = "static")]
    extern "C" {}
    include!(env!("SCHEMA_ABI"));
}
""")

def replace(text, signature, body, indent=4):
    begin = text.index('{', text.index(signature))+1
    end = text.index('\n'+' '*indent+'}',begin)
    return text[:begin]+'\n'+body+text[end:]

path = src/'registry.rs'
r = path.read_text().replace('pub(crate) struct Schema {','pub(crate) struct Schema {\n    wire: WireLists,')
r = r.replace("hz: 60,", "hz: defaults.hz,").replace("page_rows: 512,", "page_rows: defaults.rows as usize,")
r = r.replace("pub fn new() -> Self {", "pub fn new() -> Self {\n        let defaults=crate::gc::gc_registration_new().unwrap();")
r = replace(r,'pub fn new(registration:', '        resolve(registration)')
r = replace(r,'fn fmt(&self, f:', (here/'display.rs').read_text())
r = replace(r,'pub fn owner(','''        let owners: Vec<_> = self.owners.iter().map(|x| x.0.0).collect();
        match crate::gc::gc_schema_owner(self.registration.lists[0].id.0, &owners, list.0).unwrap() {
            0 => Owner::Core,
            u32::MAX => Owner::None,
            i => Owner::Capability(self.owners[i as usize-1].1),
        }''')
r = replace(r,'pub fn has_cue(', '        crate::gc::gc_schema_has_cue(&self.wire.words,kind.id).unwrap()')
r = replace(r,'pub fn name(&self, id:', '''        let row=crate::gc::gc_schema_name(&self.wire.words,id).unwrap();
        self.wire.names.get(row as usize).copied()''')
r = replace(r,'pub fn saved_column(', '''        let wire=WireLists::lists(&self.lists);
        let row=crate::gc::gc_registration_saved_column(&wire.words,id).unwrap();
        if row==u32::MAX { return None; }
        let slot=wire.words.chunks_exact(4).take(row as usize).filter(|r| matches!(r[0],1|2)).count();
        let c=self.lists.iter().flat_map(|l|l.columns).nth(slot)?;
        Some((c,(c.kind)(64).shape()?))''')
r = replace(r,'pub(crate) fn check_layouts(', (here/'layouts.rs').read_text())
r = replace(r,'pub fn read_rows(', (here/'read_rows.rs').read_text())
r += (here/'shapes.rs').read_text()
r += (here/'transport.rs').read_text() + (here/'resolve.rs').read_text()
path.write_text(r)
for file in (copy/'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes() == (reference/file.relative_to(copy)).read_bytes()

path = src/'engine.rs'
e = path.read_text().replace('fn owned<C: Stored>(w: &World, key: &EngineKey)',
                             'fn owned<C: Stored>(w: &World, key: &EngineKey, op: u32)')
e = e.replace('key.list == Some(C::LIST) || w.hier.fault(HierFault::DoorIgnoresKey)',
'''crate::gc::gc_engine_write(op,key.list.is_some(),key.list.map_or(0, |l| l.0),
        C::LIST.0,w.hier.fault(HierFault::DoorIgnoresKey)).unwrap()''')
for op in range(3):
    e=e.replace('owned::<C>(w, key);',f'owned::<C>(w, key, {op});',1)
e = replace(e,'pub fn changed<C:', '''        let store=&self.world.store;
        store.marked_presence::<C>(since).filter_map(move |(index,present)| {
            let entity=store.at(index);
            crate::gc::gc_engine_marks_changed(present,entity.is_some()).unwrap().then_some(entity).flatten()
        })''')
e = e.replace('if entities.len() < 8 {\n                    entities.extend(world.store.at(index));',
'''let entity=world.store.at(index);
                if crate::gc::gc_engine_marks_activity(false,entities.len() as u32,entity.is_some()).unwrap()==2 {
                    entities.extend(entity);''')
e = e.replace('crate::Cost::Bytes(0)','crate::Cost::Bytes(crate::gc::gc_engine_derived_capability_invalidate(0).unwrap().bytes)')
for op in [1,3]:
    e=e.replace('        self.invalidate();',
        f'        if crate::gc::gc_engine_derived_capability_invalidate({op}).unwrap().invalidate!=0 {{ self.invalidate(); }}',1)
path.write_text(e)
