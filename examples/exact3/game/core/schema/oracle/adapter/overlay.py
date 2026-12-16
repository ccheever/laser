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
shutil.copyfile(here.parent/'limits.rs',src.parent/'examples/schema_limits.rs')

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
    # Negative control only. Keep the original read body so the probe can
    # return the correct Rust answer without going through the K library.
    if signature == 'pub fn read_rows(':
        original = text[begin:end]
        # Both adapter paths call the same code. The discard control
        # redirects publication to a throwaway writer and returns stock.
        body = """
        let candidate = |to: &mut Writer| -> Option<Result<usize, DecodeError>> {
""" + body + """
        };
        if std::env::var_os("SCHEMA_TEST_DISCARD_ROWS").is_some() {
            let _ = candidate(&mut Writer::new());
        } else if std::env::var_os("SCHEMA_TEST_SKIP_ROWS").is_none() {
            return candidate(to);
        }
""" + original
    return text[:begin]+'\n'+body+text[end:]

# Retain the constructor's clone decision even for Clone without Drop.
page = copy/'game/store/src/page.rs'
body = page.read_text().replace('pub struct Kind {','pub struct Kind {\n    schema_owned: bool, schema_align: usize,')
body = body.replace('drops: row.drops,','drops: row.drops, schema_owned: false, schema_align: row.layout.align(),')
assert body.count('clone_rows::<C>)') == 2
body = body.replace('clone_rows::<C>)','clone_rows::<C>).schema_owned()')
page.write_text(body + """
impl Kind {
    fn schema_owned(mut self) -> Self { self.schema_owned = true; self }
    pub fn schema_spec(&self) -> [u64; 6] {
        [self.id, self.size as u64, self.schema_align as u64, (self.class != Class::Saved) as u64,
         self.schema_owned as u64, self.drops as u64]
    }
    pub fn schema_install(&mut self, words: &[u64], slot: usize) {
        // The unsafe typed operations may only use the matching allocation.
        let layout = Layout::from_size_align(words[3].try_into().unwrap(), words[1].try_into().unwrap()).unwrap();
        assert_eq!(self.layout, layout);
        assert_eq!(self.id, words[0]);
        assert_eq!(self.offset as u64, words[2]);
        assert_eq!(words[4], if self.codec.is_some() { slot as u64 } else { u32::MAX as u64 });
        self.layout = layout;
        self.offset = words[2] as usize;
        self.id = words[0];
    }
    pub fn schema_layout(&self) -> (u64, u32, u32, u32, u32, u32, [u64; 3]) {
        (self.size as u64, self.rows as u32, (self.class != Class::Saved) as u32,
         self.schema_owned as u32, self.drops as u32, self.codec.is_some() as u32,
         [self.layout.align() as u64, self.offset as u64, self.layout.size() as u64])
    }
}
""")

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
r = replace(r,'pub fn kinds(', (here/'kinds.rs').read_text())
r = replace(r,'pub fn hz(', '        self.settings(true, hz as u64)')
r = replace(r,'pub fn page_rows(', '        self.settings(false, rows as u64)')
r = replace(r,'pub fn list(', '        self.append_registration(0, Some(list), None, None)')
r = replace(r,'pub fn capability(', '        self.append_registration(1, list, Some(make), None)')
r = replace(r,'pub fn capability_with_boundary(', '        self.append_registration(2, list, Some(make), Some(boundary))')
r += (here/'registration.rs').read_text()
r = replace(r,'pub fn supplied_ids(', (here/'supplied.rs').read_text())
r = replace(r,'pub fn saved_column(', '''        let wire=WireLists::lists(&self.lists);
        let slot=crate::gc::gc_registration_saved_slot(&wire.words,id).unwrap() as usize;
        if slot==u32::MAX as usize { return None; }
        let c=self.lists.iter().flat_map(|l|l.columns).nth(slot)?;
        Some((c,(c.kind)(64).shape()?))''')
r = replace(r,'pub(crate) fn check_layouts(', (here/'layouts.rs').read_text())
r = replace(r,'pub fn read_rows(', (here/'read_rows.rs').read_text())
r += (here/'transport.rs').read_text() + (here/'resolve.rs').read_text()
path.write_text(r)
for file in (copy/'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes() == (reference/file.relative_to(copy)).read_bytes()

for name, addition in [('column/marks.rs','column.rs'),('marks.rs','store.rs')]:
    with (copy/'game/store/src'/name).open('a') as f:
        f.write((here/addition).read_text())

path = src/'engine.rs'
e = path.read_text().replace('fn owned<C: Stored>(w: &World, key: &EngineKey)',
                             'fn owned<C: Stored>(w: &World, key: &EngineKey, op: u32)')
e = replace(e,'fn owned<C:', (here/'owned.rs').read_text(), 0)
for op in range(3):
    e=e.replace('owned::<C>(w, key);',f'owned::<C>(w, key, {op});',1)
e = replace(e,'pub fn changed<C:', '''        let store=&self.world.store;
        store.schema_windows(store.slot::<C>(),schema_probe,since.0).filter_map(move |(index,present)| {
            let entity=store.at(index);
            crate::gc::gc_engine_marks_changed(present,entity.is_some()).unwrap().then_some(entity).flatten()
        })''')
e = replace(e,'pub(crate) fn activity(', (here/'activity.rs').read_text())
e = replace(e,'pub fn changed_pages<C:', (here/'pages.rs').read_text())
e = e.replace('crate::Cost::Bytes(0)','crate::Cost::Bytes(crate::gc::gc_engine_derived_capability_invalidate(0).unwrap().bytes)')
for op in [1,3]:
    e=e.replace('        self.invalidate();',
        f'        if crate::gc::gc_engine_derived_capability_invalidate({op}).unwrap().invalidate!=0 {{ self.invalidate(); }}',1)
e = replace(e,'pub fn marked<C:', '''        let store=&self.world.store;
        store.schema_windows(store.slot::<C>(),schema_probe,since.0).map(|(index,_)| index)''')
path.write_text(e+(here/'window.rs').read_text())

# Dispatch the three compiled core columns inside the existing change
# guard and scratch epoch. Open game callbacks retain the stock path.
with (src/'hier.rs').open('a') as f:
    f.write((here/'rebuild.rs').read_text())
path = src/'sim.rs'
s = path.read_text()
needle = '                if let Some(rebuild) = entry.rebuild {'
assert s.count(needle) == 1
path.write_text(s.replace(needle, '''                if crate::hier::schema_rebuild(&mut sim.world, slot, entry.id) {
                    continue;
                }
''' + needle))

# Select scalar argument codecs by the registered Rust type. Keep the
# original evolving reader for game-defined and aggregate arguments.
s = path.read_text()
needle = '            let mut r = Reader::evolving(bytes, wire);'
assert s.count(needle) == 1
s = s.replace('impl Calls {', (here/'scalar.rs').read_text() + '\nimpl Calls {', 1)
s = s.replace(needle, '''            if let Some(tag) = schema_tag::<G::Args>() {
                let bits = schema_decode_scalar(tag, bytes)?;
                return Ok(schema_value!(Rc, tag, bits));
            }
''' + needle)
needle = 'encode_args: |a, w| args::<G>(a).encode(w),'
assert s.count(needle) == 1
path.write_text(s.replace(needle, '''encode_args: |a, w| match schema_tag::<G::Args>() {
                Some(tag) => schema_encode_scalar(tag, args::<G>(a), w),
                None => args::<G>(a).encode(w),
            },'''))

# K selects sealed and cached hits, typed page callbacks or canonical encoding.
# Reuse one state across windows. The length prefix belongs to the stream.
path = src/'resources.rs'
s = path.read_text().replace('use crate::data::{Hasher, Writer};','use crate::data::Writer;')
begin=s.index('        if content && !rehash {',s.index('pub fn hash('))
end=s.index('        scratch.clear();',begin)
s=s[:begin]+'''        let plan = crate::gc::gc_resource_hash_plan(content, rehash, cached, cell.get().is_some(),
            self.slots[slot].paged_hash.is_some(), cell.get().unwrap_or_default()).unwrap();
        match plan.action {
            0 => panic!("sealed content has a digest"),
            1 | 2 => return plan.digest,
            3 => {
                if let Some(value) = self.slots[slot].value.borrow().as_ref() {
                    let hash = self.slots[slot].paged_hash.unwrap();
                    let digest = hash(&**value, cached);
                    cell.set(Some(digest));
                    return digest;
                }
            }
            4 => {}
            _ => unreachable!(),
        }
''' +s[end:]
before = '''        let mut hash = Hasher::new();
        hash.bytes(scratch.as_bytes());'''
assert s.count(before) == 1
s = s.replace(before, '''        let input = scratch.as_bytes();
        let mut state = [0; 6];
        let mut at = 0;
        let digest = loop {
            let end = at + (input.len() - at).min(65536);
            let last = end == input.len();
            let part = crate::gc::gc_engine_resource_chunk(
                &input[at..end], input.len() as u64, at == 0, last, &mut state,
            ).unwrap();
            if last { break part; }
            at = end;
        };''')
assert s.count('hash.finish()') == 2
path.write_text(s.replace('hash.finish()', 'digest'))

# Borrow the current recorder bank only for the K step. A debug site
# travels beside a newly accepted outside key in the staging bank.
path=src/'read.rs'
s=path.read_text()
a=s.index("impl Recorder<'_> {")
b=s.index('impl exact_game_store::ReadObserver',a)
s=s[:a]+(here/'record.rs').read_text()+s[b:]
s=s.replace("pub outside: RefCell<Dependencies>,", "pub outside: SchemaOutside,")
s=s.replace('r.record(Dependency::Resource(slot));',
            'r.schema_step(4,[slot as u64,0,0],Some(std::panic::Location::caller()));')
s=replace(s,'pub fn before(&self, tick:', '''        let now=self.world.tick();
        if let Some(r)=self.recorder {
            r.schema_step(6,[now.0,tick.0,0],None);
        }
        now<tick''')
path.write_text(s)
path=src/'present.rs'
path.write_text(path.read_text().replace('    pub outside_tick: Option<crate::Tick>,','''    pub outside_tick: Option<crate::Tick>,
    #[cfg(debug_assertions)]
    pub schema_site: Option<exact_game_store::At>,
    #[cfg(debug_assertions)]
    schema_sites: Vec<(Dep,exact_game_store::At)>,
    #[cfg(debug_assertions)]
    schema_site_staging: Vec<(Dep,exact_game_store::At)>,'''))
path=src/'present/driver.rs'
s=path.read_text().replace('    scopes.epoch += 1;', '''    #[cfg(debug_assertions)]
    {
        scopes.schema_site=outside.and_then(|key| scopes.schema_sites.iter()
            .find_map(|&(dep,site)| (dep==key).then_some(site)));
    }
    scopes.epoch += 1;''')
s=s.replace('outside: std::cell::RefCell::new(outside_reads),','''outside: crate::read::SchemaOutside {
            bank: std::cell::RefCell::new(outside_reads),
            #[cfg(debug_assertions)]
            sites: {
                scopes.schema_site_staging.clear();
                std::cell::RefCell::new(std::mem::take(&mut scopes.schema_site_staging))
            },
        },''')
s=s.replace('recorder.outside.borrow()', 'recorder.outside.bank.borrow()')
s=s.replace('recorder.outside.take());','''recorder.outside.bank.take());
    #[cfg(debug_assertions)]
    {
        scopes.schema_site_staging=std::mem::replace(&mut scopes.schema_sites,recorder.outside.sites.take());
        exact_game_store::contract(&mut scopes.schema_site_staging,scopes.schema_sites.len());
    }''')
path.write_text(s)
path=src/'warn.rs'
path.write_text(path.read_text().replace('''                WarningKind::PresentOutside,
                std::panic::Location::caller(),''','''                WarningKind::PresentOutside,
                sim.scopes.schema_site.unwrap_or_else(|| std::panic::Location::caller()),'''))
path=src/'present/publish.rs'
path.write_text(path.read_text().replace('.outside\n                .borrow()', '.outside.bank\n                .borrow()'))
