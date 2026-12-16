"""Install forwarding bodies only in a scratch copy. Keep Rust tests intact."""
from .page import page
from .directory import directory, directory_users
from .ties import queue
from .stats import counters, snapshots
from .holds import holds
from .life import life
from .query import queries
from .advice import advice
from .paged import paged
import re
import shutil
import runpy
from pathlib import Path


def replace(text, start, end, body):
    first = text.index(start)
    last = text.index(end, first + len(start))
    return text[:first] + body + text[last:]


def body(text, method, code):
    pos = text.index('{', text.index('fn ' + method + '('))
    indent = re.search(r'^( *)[^\n]*fn ' + method + r'\(', text, re.M)[1]
    end = text.index('\n' + indent + '}', pos)
    return text[:pos+1] + '\n' + code + text[end:]


def stats(s):
    s = counters(s, replace)
    s = body(s, 'occupancy', '''
        let bits = crate::k::gs_stats_occupancy(self.live_rows as u64, self.allocated_pages as u64,
            self.page_rows as u64, usize::MAX as u64).unwrap();
        assert!(bits != u32::MAX, "attempt to multiply with overflow");
        f32::from_bits(bits)''')
    s = body(s, 'copy_amplification', '''
        f32::from_bits(crate::k::gs_column_stats_copy_amplification(
            self.rows_written, self.row_bytes as u64, self.bytes_copied).unwrap())''')
    return body(s, 'projected_64_row_bytes', '''
        let r = crate::k::gs_stats_projected(
            self.page_rows as u64, self.pages_copied,
            self.copied_subpages_64, self.row_bytes as u64).unwrap();
        (r.present != 0).then_some(r.value)''')


def component(s):
    traits = 'Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash'
    assert s.count(traits) == 1
    s = s.replace(traits, 'Debug, Eq')
    s += '''
impl Default for Entity {
    fn default() -> Self {
        let e = crate::k::gs_entity_default().unwrap();
        Self { index: e.index, generation: e.generation }
    }
}
impl Ord for Entity {
    fn cmp(&self, b: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering::*;
        match crate::k::gs_entity_compare(self.index, self.generation, b.index, b.generation).unwrap() {
            0 => Less,
            1 => Equal,
            2 => Greater,
            _ => unreachable!(),
        }
    }
}
impl PartialOrd for Entity {
    fn partial_cmp(&self, b: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(b)) }
}
impl PartialEq for Entity {
    fn eq(&self, b: &Self) -> bool { self.cmp(b).is_eq() }
}
impl std::hash::Hash for Entity {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let feed = crate::k::gs_entity_hash(self.index, self.generation).unwrap();
        state.write_u32((feed >> 32) as u32);
        state.write_u32(feed as u32);
    }
}
'''
    s = body(s, 'fmt', '''
        let mut bytes = [0; 21];
        let n = crate::k::gs_entity_display(&mut bytes, self.index, self.generation).unwrap();
        f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())''')
    s = body(s, 'encode', '''
        let mut bytes = [0; 8];
        let n = crate::k::gs_entity_encode(&mut bytes, self.index, self.generation).unwrap();
        w.raw(&bytes[..n as usize]);''')
    s = body(s, 'decode', '''
        let start = r.position();
        let view = r.rest();
        let result = crate::k::gs_entity_decode(&view[..view.len().min(8)]).unwrap();
        r.take(result.pos as usize)?;
        if result.code != 0 {
            return Err(DecodeError::End { at: start + result.at as usize });
        }
        Ok(Entity { index: result.index, generation: result.generation })''')
    s = body(s, 'shape', '''
        // The Data interface requires static names. Intern the first output
        // in fixed storage and compare each subsequent call with it.
        static NAMES: std::sync::OnceLock<[u8; 21]> = std::sync::OnceLock::new();
        let mut names = [0; 21];
        let mut parts = [0; 11];
        assert!(crate::k::gs_entity_schema(&mut names, &mut parts).unwrap());
        let bytes = NAMES.get_or_init(|| names);
        assert_eq!(*bytes, names);
        let names = std::str::from_utf8(bytes).unwrap();
        let mut at = parts[0] as usize;
        let name = &names[..at];
        let mut fields = Vec::with_capacity(parts[1] as usize);
        assert_eq!(parts[2], 0, "unexpected retired field tags");
        for spec in parts[3..].chunks_exact(4).take(parts[1] as usize) {
            let end = spec[3] as usize;
            fields.push(Field {
                tag: spec[0],
                name: &names[at..end],
                shape: match spec[1] { 3 => Shape::U32, _ => unreachable!() },
                default: match spec[2] { 0 => None, _ => unreachable!() },
            });
            at = end;
        }
        Shape::Record(Record {
            id: crate::k::gs_entity_shape().unwrap(),
            name, fields, retired: exact_game_data::Retired::default(),
        })''').replace('{fnv1a, Data', '{Data')
    return body(s, 'listed_slot', '''
    // Rust tuples have no stable ABI. Offer consecutive bounded loans to K
    // and continue only when the entire loan lacks the registration.
    let mut local = [0u64; 64];
    for batch in bases.chunks(32) {
        let words = &mut local[..2 * batch.len()];
        for (slot, (id, base)) in words.chunks_exact_mut(2).zip(batch) {
            slot.copy_from_slice(&[id.0, u64::from(*base)]);
        }
        match crate::k::gs_listed_slot_mode(words, list.0, index, cfg!(store_wrapping)).unwrap() {
            4294967296 => continue,
            4294967297 => panic!("attempt to add with overflow"),
            slot => return slot as usize,
        }
    }
    panic!("`{name}` belongs to a list this game does not register; add its crate's `list()` to the game's registration")''')


def reduce(s):
    s = body(s, 'new', '''
        let key = crate::k::gs_rounded(value.to_bits()).unwrap();
        assert!(key != 0x80000000, "NaN key: supply a number");
        Rounded(key as i32)''')
    s = s.replace('v.iter().all(|x| x.is_finite())', 'crate::k::gs_finite(&v).unwrap()')
    s = replace(s, '            let gap = at', '\n        })', '''
            let bits = crate::k::gs_distance(&point, &at).unwrap();
            assert!(bits != 0x80000000, "NaN key: supply a number");
            Rounded(bits as i32)''')
    return replace(s, '            match found.cmp', '            (best, winner, item)', '''
            let pack = |e: Entity| (u64::from(e.index) << 32) | u64::from(e.generation);
            let order = (found.cmp(&best) as i32 + 1) as u32;
            let result = crate::k::gs_best(pack(winner), tied.map_or(u64::MAX, pack),
                pack(entity), order, wins == Ordering::Greater, by_walk).unwrap();
            tied = (result.other != u64::MAX).then_some(Entity {
                index: (result.other >> 32) as u32, generation: result.other as u32,
            });
            if result.take == 0 { continue; }
''')


def work(s):
    s = queue(s, body)
    s = s.replace('cell::{Cell, RefCell}', 'cell::RefCell')
    s = replace(s, 'impl Fault {', '#[cfg(debug_assertions)]\nstruct Inner', '')
    s = replace(s, '    values: [Cell<u64>', '    ties: RefCell', '')
    s = replace(s, '            values: std::array::from_fn', '            ties: RefCell', '')
    s = body(s, 'get', '''
        #[cfg(debug_assertions)]
        return crate::k::gs_counters_get(&self.values, _count as u32).unwrap();
        #[cfg(not(debug_assertions))]
        0''')
    s = body(s, 'add', '''
        #[cfg(debug_assertions)]
        assert!(self.inner.ties.borrow_mut().owner().gs_count(
            0, _count as u32, _n).unwrap(), "attempt to add with overflow");''')
    s = body(s, 'counters', '''
        #[cfg(debug_assertions)]
        {
            let mut result = Counters::default();
            assert!(self.inner.ties.borrow_mut().owner().gs_snapshot(0, &mut result.values).unwrap());
            result
        }
        #[cfg(not(debug_assertions))]
        Counters::default()''')
    s = body(s, 'reset', '''
        #[cfg(debug_assertions)]
        assert!(self.inner.ties.borrow_mut().owner().gs_reset(0).unwrap());''')
    s = body(s, 'fault', '''
        #[cfg(debug_assertions)]
        return self.inner.ties.borrow_mut().owner().gs_fault(0, _fault as u32).unwrap();
        #[cfg(not(debug_assertions))]
        false''')
    s = body(s, 'permute', '''
        assert!(self.inner.ties.borrow_mut().owner().gs_permute(
            0, seed.unwrap_or_default(), seed.is_some()).unwrap());''')
    s = body(s, 'permuted', '''
        let settings = self.settings();
        (settings[3] != 0).then_some(settings[2])''')
    s = body(s, 'copy_mode', '''
        let settings = self.settings();
        assert!(other.inner.ties.borrow_mut().owner().gs_install_settings(0, &settings).unwrap());''')
    s = body(s, 'inject', '''
        assert!(self.inner.ties.borrow_mut().owner().gs_inject(0, fault as u32, false).unwrap(),
            "{fault:?} can break memory safety: inject it with `inject_unsound`");''')
    s = body(s, 'inject_unsound', '''
        assert!(self.inner.ties.borrow_mut().owner().gs_inject(0, fault as u32, true).unwrap());''')
    return s + '''
#[cfg(debug_assertions)]
impl Work {
    fn settings(&self) -> [u64; 4] {
        let mut settings = [0; 4];
        assert!(self.inner.ties.borrow_mut().owner().gs_settings(0, &mut settings).unwrap());
        settings
    }
}

#[cfg(debug_assertions)]
impl Queue {
    fn owner(&mut self) -> &mut notes::host::Session {
        self.session.get_or_insert_with(|| {
            let mut s = notes::host::Session::new(1).unwrap();
            s.create(0).unwrap();
            s
        })
    }
}
'''


def present(s):
    fields = ', '.join(re.findall(r'pub (\w+): u64,', s))
    s = s.replace('Debug, Default, PartialEq, Eq', 'Debug, Eq')
    return s + '''
impl Default for PresentWork {
    fn default() -> Self {
        let crate::k::GsPresentWork { FIELDS } = crate::k::gs_present_work_default().unwrap();
        Self { FIELDS }
    }
}
impl PartialEq for PresentWork {
    fn eq(&self, other: &Self) -> bool {
        let bridge = |Self { FIELDS }| crate::k::GsPresentWork { FIELDS };
        crate::k::gs_present_work_equal(&bridge(*self), &bridge(*other)).unwrap()
    }
}
'''.replace('FIELDS', fields)


def install(lane, build):
    copy = lane/'scratch/store-overlay'
    original = lane/'rust'
    if not copy.exists():
        shutil.copytree(original, copy, symlinks=True)
    src = copy/'game/store/src'
    stock = original/'game/store/src'
    for name, patch in [('column_stats', stats), ('work', work), ('reduce', reduce),
                        ('present_work', present), ('component', component)]:
        path = name + '.rs'
        (src/path).write_text(patch((stock/path).read_text()))
    (src/'holds.rs').write_text(holds((stock/'holds.rs').read_text(), replace, body))
    pages = page((stock/'page.rs').read_text(), replace, body)
    (src/'page.rs').write_text(directory(pages, replace, body))
    (src/'lib.rs').write_text(life(src, stock, replace, body) + '''
#[allow(unused_imports, dead_code)]
mod k {
    include!(env!("STORE_BINDINGS"));
}
''')
    (src.parent/'build.rs').write_text('''
fn main() {
    println!("cargo:rustc-link-search=native={}", env!("STORE_BUILD"));
    println!("cargo:rustc-link-lib=static=gs");
    println!("cargo:rustc-link-lib=static=slab");
    println!("cargo:rustc-link-lib=static=directory");
    println!("cargo:rustc-link-lib=static=holds");
    println!("cargo:rustc-link-lib=static=ties");
    println!("cargo:rerun-if-changed={}/libties.a", env!("STORE_BUILD"));
    println!("cargo:rerun-if-changed={}/libholds.a", env!("STORE_BUILD"));
    println!("cargo:rerun-if-changed={}/libslab.a", env!("STORE_BUILD"));
    println!("cargo:rerun-if-changed={}/libdirectory.a", env!("STORE_BUILD"));
    println!("cargo:rerun-if-changed={}/libgs.a", env!("STORE_BUILD"));
}
''')
    queries(src, stock, replace, body)
    paged(src, stock, replace, body)
    snapshots(src, replace)
    directory_users(src, replace)
    (src/"refusal.rs").write_text(advice((stock/"refusal.rs").read_text(), replace))
    for patch in sorted(Path('.').glob('*/oracle/adapter.py')):
        adapter = runpy.run_path(str(patch))
        adapter['install'](src, stock, replace, body)
        if patch == Path('holds/oracle/adapter.py'):
            refusal = src/'refusal.rs'
            refusal.write_text(adapter['locate'](refusal.read_text(), replace))
    # The independent holds probe uses the stock Column field. In the
    # combined store, fetch its slot from the retained schema instead.
    roots = src/'holds.rs'
    text = roots.read_text().replace('col.fallback.unwrap()', 'col.fallback().unwrap()')
    assert 'store.add(col.fallback().unwrap())' in text
    roots.write_text(text)
    from .registration import install as register_kinds
    register_kinds(src, stock, replace, body)
    for crate in ('store', 'core'):
        for p in (original/'game'/crate/'tests').rglob('*'):
            if p.is_file():
                assert p.read_bytes() == (copy/p.relative_to(original)).read_bytes()
    return copy/'game'
