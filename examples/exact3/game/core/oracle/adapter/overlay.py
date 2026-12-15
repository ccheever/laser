"""Swap only the covered bodies in a scratch copy. No changes to tests."""
from pathlib import Path
import os
import re
import shutil
import sys
import subprocess

out = Path(sys.argv[1])
# The standalone Delivery adapter reuses chance and LZ from libgc.a.
# Only the root check supplies World and Resources in libjoined.a.
assert sys.argv[2:] in ([], ['--joined'])
joined = sys.argv[2:] == ['--joined']
root = out / 'integrated'
here = Path(__file__).resolve().parent
reference = Path(os.environ["RUST_TREE"])
# The Schema overlay owns the initial scratch copy when the full
# manifest includes it. Reuse its registration and engine changes.
schema = joined and (out/'checks').exists() and 'schema' in (out/'checks').read_text().splitlines()
if schema:
    entry = Path(os.environ['GC_ROOT'])/'schema/oracle/adapter/overlay.py'
    subprocess.run([sys.executable, entry], cwd=out, check=True)
else:
    shutil.copytree(reference, root, symlinks=True)
src = root / 'game/core/src'
shutil.copyfile(here / 'chance.rs', src / 'chance.rs')
shutil.copyfile(here / 'lz.rs', src / 'save/lz.rs')
mix, = re.findall(r'const GC_CHANCE_ID: u64=(\w+)', (out / 'gc.lsrk').read_text())
with (src / 'chance.rs').open('a') as f:
    f.write(f'\npub const CHANCE_ID: u64 = {mix};\n')
if schema:
    lib = src / 'lib.rs'
    code = lib.read_text()
    for before, after in [('name = "schema", kind = "static"', 'name = "joined", kind = "static"'),
                          ('env!("SCHEMA_ABI")', 'env!("GC_ABI")')]:
        assert code.count(before) == 1, before
        code = code.replace(before, after)
    lib.write_text(code)
else:
    with (src / 'lib.rs').open('a') as f:
        f.write('''
#[allow(unsafe_code, unused_imports, dead_code)]
mod gc {
    #[link(name = "ARCHIVE", kind = "static")]
    extern "C" {}
    include!(env!("GC_ABI"));
}
'''.replace('ARCHIVE', 'joined' if joined else 'gc'))
p = src / 'world.rs'
s = p.read_text()
for method in ['roll', 'roll_n', 'roll_at', 'roll_n_at']:
    pos = s.index('{', s.index('pub fn ' + method + '(')) + 1
    end = s.index('\n    }', pos)
    explicit, numbered = method.endswith('_at'), '_n' in method
    at, index = ('at.0' if explicit else '0'), ('i' if numbered else '0')
    fault = 'self.store.work().fault(Fault::RollAtWorldTick)' if explicit else 'false'
    s = (s[:pos] + f'\n        chance::draw(self.seed, self.tick, {at}, key.words(), {index}, '
         f'{str(explicit).lower()}, {str(numbered).lower()}, {fault}, purpose)' + s[end:])
p.write_text(s)
if joined:
    from owner import build
    with (src/'lib.rs').open('a') as f:
        for stem, archive, binding in build(out.resolve()):
            f.write(f"""
#[allow(unsafe_code, unused_imports, dead_code)]
mod {stem} {{
    #[link(name = "{archive}", kind = "static")]
    extern "C" {{}}
    include!(r#"{binding}"#);
}}
""")
    # World supplies the queue that Tree drains. Leave hierarchy
    # traversal, generation filtering and publication in their owner.
    s += '\n' + (here/'breaks.rs').read_text()
    hier = src/'hier.rs'
    code = hier.read_text()
    old = 'pub breaks: RefCell<Vec<Entity>>,'
    assert code.count(old) == 1
    hier.write_text(code.replace(old, 'pub breaks: RefCell<crate::world::PendingBreaks>,'))
    start = s.index('        crate::pose::bind_fallback(&mut store);')
    end = s.index('            outbox: RefCell::default()', start)
    s = s[:start] + (here / 'construct.rs').read_text() + s[end:]
    for old, new in [
        ('pub(crate) posed: Revision,', 'pub(crate) posed: crate::gc::GcPoseCursor,'),
        ('posed: Revision(0),',
         'posed: crate::gc::GcPoseCursor { published: plan.posed, pending: 0, running: false },'),
    ]:
        assert s.count(old) == 1, old
        s = s.replace(old, new)
    start = s.index('        let read = self.store.revision();', s.index('    pub fn propagate('))
    end = s.index('\n    }', start)
    s = s[:start] + (here/'propagation.rs').read_text().rstrip() + s[end:]
    for file, owner in [('sim.rs', 'sim'), ('checkpoints.rs', 'self')]:
        unit = src/file
        code = unit.read_text()
        old = f'{owner}.world.posed = {owner}.world.store.revision();'
        assert code.count(old) == 1, old
        unit.write_text(code.replace(old, f'{owner}.world.adopt_poses();'))
    for method, body in {
        'tick': 'Tick(crate::gc::gc_world_tick(self.tick).unwrap().value)',
        'hz': 'crate::gc::gc_world_hz(self.schema.registration.hz).unwrap()',
        'dt': 'crate::gc::gc_world_dt(self.schema.registration.hz).unwrap()',
    }.items():
        pos = s.index('{', s.index('    pub fn ' + method + '(&self)')) + 1
        end = s.index('\n    }', pos)
        s = s[:pos] + '\n        ' + body + s[end:]
    # Store.at does exactly one allocator probe. Give K the row
    # instead of asking the host to compare the requested generation.
    old = '        self.store.alive(entity)'
    assert s.count(old)==1
    s = s.replace(old, """        let row = self.store.at(entity.index);
        crate::gc::gs_allocator_matches(
            row.map_or(0, |e| e.generation), entity.generation, row.is_some(),
        ).unwrap()""")
    # Resolve typed holds in Store. Only a missing row asks K to write
    # a reason. Keep the release Wasm refusal channel of the original.
    start = s.index('    /// As [`World::get`], failing')
    s = s[:start] + (here/'missing.rs').read_text() + '\n' + s[start:]
    for need, get in [('require', 'get'), ('require_mut', 'get_mut')]:
        old = f'        self.store.{need}(entity)'
        assert s.count(old) == 1
        s = s.replace(old, f'''        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        {{ self.store.{need}(entity) }}
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        {{ self.store.{get}(entity).unwrap_or_else(|| self.missing_component::<C>(entity)) }}''')
    start = s.index('    fn leaving(&self, what: &str)')
    end = s.index('    /// Appends a message', start)
    s = s[:start] + (here / 'emission.rs').read_text() + '\n' + s[end:]
    start = s.index('        self.leaving("a message")')
    end = s.index('        let message = Message', start)
    s = s[:start] + '        self.leaving(0, None);\n' + s[end:]
    start = s.index('        self.leaving("a cue")')
    end = s.index('        let (work, mut steps)', start)
    s = s[:start] + '        self.leaving(1, Some(kind));\n' + s[end:]
    for old, new in [('        work.add(Count::Cues, 1);\n', ''),
                     ('self.leaving("a break")', 'self.leaving(2, None)')]:
        assert s.count(old) == 1, old
        s = s.replace(old, new)
    start = s.index("        struct Taken<'w> {", s.index('pub(crate) fn boundaries('))
    end = s.index('\n    }', start)
    s = s[:start] + (here / 'boundary.rs').read_text().rstrip() + s[end:]
    start = s.index('        let found = self.capabilities.iter().position(')
    end = s.index('\n    }', start)
    s = s[:start] + (here / 'capability.rs').read_text().rstrip() + s[end:]
    assert s.count('self.capability_at::<T>()') == 2
    s = s.replace('fn capability_at<T: Capability>(&self)', 'fn capability_at<T: Capability>(&self, write: bool)')
    for mode in ('false', 'true'):
        s = s.replace('self.capability_at::<T>()', f'self.capability_at::<T>({mode})', 1)
    p.write_text(s)
    # K chooses the digest source and publication. Rust retains the
    # opaque paged callback, canonical serializer and cell backing.
    p = src / 'resources.rs'
    s = p.read_text()
    start = s.index('        if content && !rehash {')
    end = s.index('\n    }', start)
    s = s[:start] + (here / 'hash.rs').read_text().rstrip() + s[end:]
    # The pinned Rust references supply opaque identities. K returns
    # the ordered writes and the marks and digest options to install.
    old = '.map(|slot| slot.hash.get().filter(|_| slot.content))'
    assert s.count(old) == 1
    s = s.replace(old, """.map(|slot| {
                    let memo = slot.hash.get();
                    let saved = crate::gc::gc_resource_capture_digest(
                        slot.content, memo.is_some(), memo.unwrap_or_default(),
                    ).unwrap();
                    saved.known.then_some(saved.digest)
                })""")
    start = s.index('        let mut replaced = Vec::new();', s.index('pub fn restore('))
    end = s.index('\n    }', start)
    s = s[:start] + (here / 'restore.rs').read_text().rstrip() + s[end:]
    start = s.index('        match (a.as_ref(), b.as_ref()) {', s.index('pub fn retained_difference('))
    end = s.index('\n    }', start)
    s = s[:start] + (here / 'difference.rs').read_text().rstrip() + s[end:]
    from writes import write_bridge
    (out/'packed_resources.rs').write_text(write_bridge(s, packed=True).replace(
        'use crate::data::{Hasher, Writer};', 'use crate::data::Writer;'))
    s = write_bridge(s)
    p.write_text(s.replace('use crate::data::{Hasher, Writer};', 'use crate::data::Writer;'))
    # Import the immutable schema once. K selects the physical slot
    # and handles column refusals before the typed store sees the row.
    p = src / 'registry.rs'
    s = p.read_text()
    for before, after in [
        ('    pub saved: Vec<usize>,', '    pub(crate) stage_directory: std::cell::OnceCell<crate::staged::StageDirectory>,\n    pub(crate) boundary_hooks: std::cell::OnceCell<Vec<u8>>,'),
        ('Ok(Schema {', '            stage_directory: Default::default(),\n            boundary_hooks: Default::default(),'),
    ]:
        assert s.count(before) == 1
        s = s.replace(before, before + '\n' + after)
    p.write_text(s)
    staged = (src/'staged.rs').read_text()

    def staging(storage, init, reader, directory, lookup):
        s = staged
        for before, after in [
            ('    staged: Staged,', f'    staged: Staged,\n    count: u32,\n    occupied: {storage},'),
            ('        Some(Staging {', init + '\n        Some(Staging {'),
            ('            staged,', '            staged,\n            count: n,\n            occupied,'),
            ('        self.staged.entity(k)', '        self.check_ordinal(k, false);\n        self.staged.entity(k)'),
        ]:
            assert s.count(before) == 1
            s = s.replace(before, after)
        s += (here / 'ordinals.rs').read_text()
        s += f'\npub(crate) type StageDirectory = {directory};\n'
        start = s.index('        let found = schema')
        end = s.index('\n    }', start)
        return s[:start] + (here/lookup).read_text() + (here/reader).read_text().rstrip() + s[end:]

    (out/'packed_staged.rs').write_text(staging('Vec<Vec<u64>>',
        '        let occupied = vec![Vec::new(); self.schema.columns.len()];', 'staging_packed.rs',
        'Vec<u64>', 'columns_packed.rs'))
    (src/'staged.rs').write_text(staging('crate::stage_owner::host::Session', """
        let count = u32::try_from(self.schema.columns.len()).unwrap();
        let mut occupied = crate::stage_owner::host::Session::new(count).unwrap();
        for column in 0..count {
            occupied.create(column).unwrap();
        }""", 'staging_keys.rs',
        'std::cell::RefCell<crate::column_owner::host::Session>', 'columns.rs'))
    # The host runs operations on its real histories. K schedules their
    # captures, steps, hashes, diagnostic and release, including early exit.
    p = src / 'scratch.rs'
    s = p.read_text()
    start = s.index('struct Slot {')
    end = s.index('#[cfg(debug_assertions)]\nmod proof {')
    s = s[:start] + (here / 'scratch.rs').read_text() + '\n' + s[end:]
    start = s.index('            write!(f, "scratch ')
    end = s.index('\n        }', start)
    s = s[:start] + (here / 'scratch_text.rs').read_text().rstrip() + s[end:]
    start = s.index('            for _ in 0..ticks {')
    end = s.index('\n        }', start)
    s = s[:start] + (here / 'proof.rs').read_text().rstrip() + s[end:]
    # The release Wasm expansion still passes E0460 to the host.
    assert s.count('panic!($message);') == 1
    s = s.replace('panic!($message);', 'scratch_busy($arg);')
    p.write_text(s)
for file in (root / 'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes() == (reference / file.relative_to(root)).read_bytes()
