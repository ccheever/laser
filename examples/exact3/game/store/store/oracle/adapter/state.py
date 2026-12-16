"""Project live scalar metadata into the published records exactly once."""
import re


def install(src, replace, body):
    col = src/'column.rs'
    t=col.read_text()
    t=replace(t,'    pub revision: Cell<u64>,','    pub work: Work,','    pub meta: Cell<crate::k::GsShared>,\n')
    t=t.replace('    state: Cell<u32>,','')
    t=t.replace('self.state.get()', 'self.latch()')
    t=t.replace('self.state.set(', 'self.commit_latch(')
    t=t.replace('self.revision.get()', 'self.meta.get().revision')
    t=t.replace('self.revision.set(next);','self.update(0, next);')
    t=t.replace('''self.shared
                .pages_copied
                .set(self.shared.pages_copied.get() + 1);''','self.shared.update(1, 0);')
    t=replace(t,'    /// At least the newest mark','#[cfg(debug_assertions)]\nuse crate::column_stats', '''    meta: Cell<crate::k::GsSide>,
}

impl Side {
    fn update(&self, event: u32, value: u64) {
        let mut next = self.meta.get();
        assert!(crate::k::gs_side_event(&mut next, event, value).unwrap());
        self.meta.set(next);
    }
}

impl Shared {
    pub(crate) fn update(&self, event: u32, value: u64) {
        let mut next = self.meta.get();
        assert!(crate::k::gs_shared_event(&mut next, event, value).unwrap(),
                "attempt to add with overflow");
        self.meta.set(next);
    }
    fn latch(&self) -> u32 {
        let state = self.meta.get();
        state.changing | state.refused << 1
    }
    fn commit_latch(&self, next: u32) { self.update(4, next as u64); }
}

''')
    t=body(t,'has','''
        self.work().add(Count::PresenceProbes, 1);
        let (page, row) = self.split(index);
        let ptr = self.page(page);
        if ptr.is_null() { return false; }
        let width = self.table.kind.rows;
        // SAFETY: a held page has eight initialized, transparent mask
        // cells. This synchronous read cannot invoke component hooks.
        let words = unsafe { Kind::mask(ptr) };
        if width == 64 {
            return crate::k::gs_page_has(words[0].get(), row as u32).unwrap();
        }
        let mask = unsafe { std::slice::from_raw_parts(words.as_ptr().cast(), width/64) };
        crate::k::gs_column_find(index, index.saturating_add(1), width as u32, mask).unwrap()''')
    t=t.replace('        let (rows, marks, recent) = self.hot.get();','''
        let width = self.table.kind.rows;
        let row = crate::k::gs_column_ready(index, width as u32).unwrap() as usize;
        assert!(row < width);
        let (rows, marks, recent) = self.hot.get();''')
    t=t.replace('let (page, row) = self.split(index);\n        if crate::k::gs_column_prepare',
                'let (page, _) = self.split(index);\n        if crate::k::gs_column_prepare')
    col.write_text(t)
    for path in [col,src/'lib.rs',src/'marks.rs',*sorted((src/'column').glob('*.rs'))]:
        t=path.read_text()
        t=t.replace('shared.watermark.set(self.shared.revision.get())','shared.update(2, 0)')
        t=t.replace('shared.frozen.set(true)','shared.update(3, 1)').replace('shared.frozen.set(false)','shared.update(3, 0)')
        t=t.replace('shared.frozen.get()','(shared.meta.get().frozen != 0)').replace('self.(shared.', '(self.shared.')
        for field in ['revision','pages_copied','watermark']:
            t=t.replace('shared.'+field+'.get()', 'shared.meta.get().'+field)
        t=t.replace('shared.revision.set(', 'shared.update(0, ')
        side=r'(side|self\.sides\[page\])'
        t=re.sub(side+r'\.floor\.set\(revision\);\s*\1\.newest\.set\(revision\);',r'\1.update(1, revision);',t)
        t=re.sub(side+r'\.hashed\.set\(false\);',r'\1.update(3, 0);',t)
        t=t.replace('side.hashed.set(true);','')
        t=re.sub(side+r'\.copied_epoch\.set\(([^;]+)\);\s*\1\.copied_subpages\.set\(0\);',r'\1.update(5, \2);',t)
        t=t.replace('side.copied_subpages.set(bits.try_into().expect("subpage mask"));','side.update(6, bits as u64);')
        for event,field in enumerate(['newest','floor','epoch','hashed','hash','copied_epoch','copied_subpages']):
            t=re.sub(side+r'\.'+field+r'\.set\(([^;]+)\);',r'\1.update('+str(event)+r', \2);',t)
            read=r'\1.meta.get().'+field
            if field=='hashed': read='('+read+' != 0)'
            t=re.sub(side+r'\.'+field+r'\.get\(\)', read, t)
        path.write_text(t)
