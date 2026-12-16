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

    replace('            let mut msg = super::word(n);', '            let result = owner.borrow_mut()', '''
            let mut msg = super::word(n);
            msg[2] = u64::from(op);
            msg[1] = u64::from(matches!(option_env!("CP_INDEX_CHECKS"), Some("on")));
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
    def exactly(old, new):
        nonlocal source
        assert source.count(old) == 1, old
        source = source.replace(old, new)

    exactly('{OnceCell, RefCell}', 'RefCell')
    exactly('pub struct SizeIndex {', 'const PAGE: usize = 256;\n\npub struct SizeIndex {')
    exactly('keys: OnceCell<Rc<[Rc<str>]>>,', 'roots: Vec<Box<[Option<Rc<str>>; PAGE]>>,')
    exactly('keys: OnceCell::new(),', 'roots: Vec::new(),')
    exactly('self.call(2, 0);', 'self.bind(self.call(2, 0), &[]);')
    exactly('self.keys.take();\n        self.call(3, 0);', 'self.bind(self.call(3, 0), &[]);')
    exactly('for key in keys {', 'for key in &keys {')
    exactly('result?;\n        self.keys.take();', 'result?;\n        self.bind(m, &keys);')
    exactly('for (key, old) in middle {', 'for (key, old) in &middle {')
    exactly('self.send(9, &bytes, &moves, msg)?;\n        self.keys.take();',
            'let m = self.send(9, &bytes, &moves, msg)?;\n        self.bind(m, &middle.into_iter().map(|(key, _)| key).collect::<Vec<_>>());')
    exactly('self.send(42, &bytes, &pairs, word(0))?;\n        self.keys.take();',
            'self.bind(self.send(42, &bytes, &pairs, word(0))?, &keys);')
    for op in (5,6):
        exactly(f'self.send({op}, key.as_bytes(), &[], word(0))?;\n        self.keys.take();',
                f'self.bind(self.send({op}, key.as_bytes(), &[], word(0))?, &[key]);')
    for op in (7,8):
        exactly(f'self.keys.take();\n        Ok(self.send({op}, &[], &[], word(0))?[0] != 0)',
                f'let m = self.send({op}, &[], &[], word(0))?;\n        self.bind(m, &[]);\n        Ok(m[0] != 0)')
    replace('    fn key_snapshot(', '    pub fn key(&self,',
            Path('index/oracle/adapter/leases.rs').read_text())
    exactly('let keys = self.key_snapshot();', 'let keys = self.order();')
    assert 'self.keys' not in source and 'OnceCell' not in source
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
    replace('        #[derive(Debug)]', '// A borrow keeps',
            Path('index/oracle/adapter/debug.rs').read_text()+'\n')
    exactly('fn observe(n: u64)', 'fn observe(n: u64, op: u32)')
    exactly('observe(n);', 'observe(n, 0);')
    exactly('observe(0)', 'observe(0, 0)')
    exactly('    pub(crate) fn count(n:', '''    pub(super) fn record(op: u32, n: u64) {
        observe(n, op);
    }

    pub(crate) fn count(n:''')
    exactly('        use IndexError::*;', '''        use IndexError::*;
        #[cfg(test)]
        if matches!(op, 4 | 5 | 6 | 9 | 26 | 42) {
            m[7] = if matches!(option_env!("CP_INDEX_CHECKS"), Some("on")) {
                work::entries()
            } else {
                0
            };
        }''')
    exactly('work::count(m[9]);\n        match result {', '''if result!=0 || !matches!(op, 3 | 7 | 8) {
            work::record(op, m[9]);
        }
        match result {
            9 => panic!("work counter overflow"),
            10 => Ok(()),''')
    exactly('work::count(m[9]);', 'work::record(33, m[9]);')
    exactly('work::count(words[last]);', 'work::record(53, words[last]);')
    exactly('    pub(crate) fn resize(', """    // K requests checkpoint release if a checked clone failed
    // while the Rust journal would have been taken.
    fn whole(&mut self, op: u32, bytes: &[u8], ends: &[u32], msg: Message)
        -> Result<Message, IndexError> {
        let m = self.send(op, bytes, ends, msg)?;
        if m[8] == u64::MAX {
            self.disarm();
            panic!("work counter overflow");
        }
        Ok(m)
    }

    pub(crate) fn resize(""")
    exactly('self.send(9, &bytes, &moves, msg)?;', 'self.whole(9, &bytes, &moves, msg)?;')
    exactly('self.send(26, &[], &indices, msg)', 'self.whole(26, &[], &indices, msg)')
    # Return root edits before unwinding a charged pop or rollback.
    exactly('self.bind(self.call(3, 0), &[]);', """
        let m = self.call(3, 0);
        self.bind(m, &[]);
        #[cfg(test)]
        work::record(3, m[9]);""")
    for op in (7, 8):
        exactly(f'let m = self.send({op}, &[], &[], word(0))?;\n        self.bind(m, &[]);',
                f"""let m = self.send({op}, &[], &[], word(0))?;
        self.bind(m, &[]);
        #[cfg(test)]
        work::record({op}, m[9]);""")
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
