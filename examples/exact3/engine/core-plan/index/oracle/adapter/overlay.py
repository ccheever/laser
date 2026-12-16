"""Extend the lead's bridge only in the disposable index-only build."""
from pathlib import Path
import shutil

MODULE = Path('engine/core-plan/src/lists/index/geometry.rs')


def bridge():
    source = Path('oracle/adapter/index.rs').read_text()

    def replace(first, last, new):
        nonlocal source
        assert source.count(first) == 1 and source.count(last) == 1
        start = source.index(first)
        end = source.index(last, start)
        source = source[:start] + new + source[end:]

    replace('    use super::native::host::Session;', '    pub(crate) fn count(n:', '''
    std::thread_local! {
        static OBSERVER: core::cell::Cell<[u64; 1]> = const { core::cell::Cell::new([0]) };
    }

    fn observe(n: u64) -> u64 {
        OBSERVER.with(|slot| {
            let mut counter = slot.get();
            assert!(super::native::ffi::cp_index_charge(&mut counter, n).unwrap());
            slot.set(counter);
            counter[0]
        })
    }

''')
    replace('                let key = if ends.is_empty()', '                Err(DuplicateKey', '''
                let span = native::ffi::cp_index_rejected_key(op, ends, key.len() as u32, m[8]).unwrap();
                assert_ne!(span, u64::MAX);
                let first = (span >> 32) as usize;
                let key = &key[first..first + span as u32 as usize];
''')
    replace('        anchor.0[3] != 0', '    fn resolve(anchor:', '''
        native::ffi::cp_index_follows(&anchor.0).unwrap()
    }
''')
    replace('            let mut start = 0;', '                .collect()\n        })', '''
            (0..ends.len()).map(|i| {
                let span = native::ffi::cp_index_key_span(&ends, size[0] as u32, i as u32).unwrap();
                assert_ne!(span, u64::MAX);
                let first = (span >> 32) as usize;
                let count = span as u32 as usize;
                Rc::from(std::str::from_utf8(&data[first..first+count]).unwrap())
            })
''')
    replace('        if !native::ffi::cp_index_resolve_row(', '    pub fn retarget_anchor(', '''
        let old = native::ffi::cp_index_ticket(&anchor.0, viewport).unwrap();
        if old == u32::MAX {
            return NONE;
        }
        let new = f(old as usize).map_or(NONE, number);
        let mut ticket = [old];
        native::ffi::cp_index_reply(&mut ticket, old, new as u32).unwrap()
    }
''')
    replace('        work::count(*words.last().unwrap());', '        let sums: Vec<_>', '''
        let mut offsets = [0; 6];
        assert!(native::ffi::cp_index_decode(&words, &mut offsets).unwrap());
        let [n, _, first, sums, measured, last] = offsets.map(|i| i as usize);
        work::count(words[last]);
        assert_eq!(n, keys.len());
        let positions = Ordered(keys, &words[3..first]);
        let rows: Vec<_> = (0..n).map(|i| {
            let mut w = [0; 3];
            assert!(native::ffi::cp_index_decode_row(&words, i as u32, &mut w).unwrap());
            RowHeight {
                height: f64::from_bits(w[0]),
                generation: w[1],
                measured_epoch: (w[2] != 0).then_some(w[2]),
            }
        }).collect();
        let bits = &words[sums..measured];
        let measured = &words[measured..last];
''')
    return source


def install(rust, dest):
    # Keep all unmodified inputs read-only through sibling links. Materialize
    # only the ancestors of the overlay files. Never write through a link.
    for folder in reversed(MODULE.parents):
        (dest / folder).mkdir()
        for child in (rust / folder).iterdir():
            relative = child.relative_to(rust)
            if relative in MODULE.parents or relative == MODULE:
                continue
            if relative == Path('engine/core-plan/build.rs'):
                shutil.copyfile(child, dest / relative)
            elif child.name not in ('.git', 'target', 'node_modules'):
                (dest / relative).symlink_to(child)
    original = (rust / MODULE).read_bytes()
    assert original.count(b'#[test]') == 1
    tests = original[original.index(b'#[test]'):]
    (dest / MODULE).write_bytes(bridge().encode() + b'\n' + tests)
    for path in ('sum_tree.rs', 'work.rs'):
        (dest / MODULE.parent / path).unlink()
    build = dest / 'engine/core-plan/build.rs'
    source = build.read_text()
    assert source.count('fn main() {') == 1
    build.write_text(source.replace('fn main() {', '''fn main() {
    let abi = std::path::Path::new(env!("INDEX_ABI"));
    println!("cargo:rustc-link-search=native={}", abi.display());
    println!("cargo:rustc-link-lib=static=cpindex");
    println!("cargo:rerun-if-changed={}/libcpindex.a", abi.display());
    std::fs::copy(abi.join("idx.rs"), std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("idx.rs")).unwrap();'''))
