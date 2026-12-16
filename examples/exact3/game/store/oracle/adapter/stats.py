"""A Cell retains a slot in the K work owner. Copies of the four charges live for one ABI call."""


def counters(s, replace):
    s = s.replace('#[derive(Clone, Copy, Debug, PartialEq, Eq)]', '#[derive(Clone, Copy)]')
    s += '''
impl PartialEq for ColumnStats {
    fn eq(&self, other: &Self) -> bool {
        let fields = |s: &Self| [s.id, s.class as u64, s.row_bytes as u64, s.page_rows as u64,
            s.live_rows as u64, s.allocated_pages as u64, s.page_slots as u64,
            s.pages_copied, s.bytes_copied, s.rows_written, s.copied_subpages_64];
        crate::k::gs_stats_equal(&fields(self), &fields(other),
            self.name.as_bytes(), other.name.as_bytes()).unwrap()
    }
}

impl Eq for ColumnStats {}

impl std::fmt::Debug for ColumnStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut names = [0; 192];
        let size = crate::k::gs_stats_debug(&mut names).unwrap() as usize;
        let mut labels = std::str::from_utf8(&names[..size]).unwrap().split('|');
        let mut record = f.debug_struct(labels.next().unwrap());
        let values: [&dyn std::fmt::Debug; 12] = [
            &self.id, &self.name, &self.class, &self.row_bytes, &self.page_rows,
            &self.live_rows, &self.allocated_pages, &self.page_slots, &self.pages_copied,
            &self.bytes_copied, &self.rows_written, &self.copied_subpages_64,
        ];
        for field in values {
            record.field(labels.next().unwrap(), field);
        }
        assert!(labels.next().is_none());
        record.finish()
    }
}
'''
    return replace(s, '#[derive(Default)]', '/// Per-column occupancy', '''
pub(crate) struct ColumnCounters(Cell<u32>);

#[cfg(debug_assertions)]
impl Default for ColumnCounters {
    fn default() -> Self {
        Self(Cell::new(u32::MAX))
    }
}

#[cfg(debug_assertions)]
impl ColumnCounters {
    pub(crate) fn get(&self, work: &crate::Work) -> crate::k::GsColumnStats {
        let mut value = crate::k::gs_stats_empty().unwrap();
        let [pages, bytes, rows, subpages] = work.read_charges(self.0.get());
        value.pages_copied = pages;
        value.bytes_copied = bytes;
        value.rows_written = rows;
        value.copied_subpages_64 = subpages;
        value
    }
    pub(crate) fn set(&self, work: &crate::Work, value: crate::k::GsColumnStats) {
        self.0.set(work.write_charges(self.0.get(), &[value.pages_copied, value.bytes_copied,
            value.rows_written, value.copied_subpages_64]));
    }
    pub(crate) fn apply<R>(&self, work: &crate::Work, f: impl FnOnce(&mut crate::k::GsColumnStats) -> R) -> R {
        let mut value = self.get(work);
        let result = f(&mut value);
        self.set(work, value);
        result
    }
}

''')


def snapshots(src, replace):
    column = src/'column.rs'
    s = column.read_text()
    s = replace(s, '                self.counters\n                    .pages_copied',
                '                self.sides[page].copied_epoch', '''
                assert!(self.counters.apply(self.work(), |v|
                    crate::k::gs_stats_copy(v, self.table.kind.page_bytes()).unwrap()),
                    "attempt to add with overflow");
''')
    s = replace(s, '            if side.copied_epoch.get()', '        }\n        self.work().add(Count::RowsMarked', '''
            let bits = self.counters.apply(self.work(), |v| crate::k::gs_stats_touch(v,
                side.copied_epoch.get(), self.epoch.get(), side.copied_subpages.get() as u32,
                row as u32).unwrap());
            side.copied_subpages.set(bits.try_into().expect("subpage mask"));
''')
    write = '''self.counters
            .rows_written
            .set(self.counters.rows_written.get() + 1);'''
    assert s.count(write) == 2
    s = s.replace(write, '''assert!(self.counters.apply(self.work(), |v| crate::k::gs_stats_written(v, 1).unwrap()),
                "attempt to add with overflow");''')
    s = replace(s, '            let touched_rows: u64 = words.iter()',
                '        }\n    }\n\n    /// Releases the pages', '''
            let bits = self.counters.apply(self.work(), |v| crate::k::gs_stats_batch(v, words,
                side.copied_epoch.get(), self.epoch.get(), side.copied_subpages.get() as u32).unwrap());
            side.copied_subpages.set(bits.try_into().expect("subpage mask"));
''')
    column.write_text(s)
    codec = src/'column/codec.rs'
    s = codec.read_text()
    s = replace(s, '            self.counters.pages_copied.set(0);', '            for side in &self.sides', '''
            self.counters.set(self.work(), crate::k::gs_stats_empty().unwrap());
''')
    s = replace(s, '        let (pages_copied, bytes_copied,', '\n    }\n\n    /// Rewrites saved', '''
        let charges = self.counters.get(self.work());
        #[cfg(not(debug_assertions))]
        let charges = crate::k::gs_stats_empty().unwrap();
        let name = kind.name();
        let r = crate::k::gs_stats_snapshot(&charges, kind.id(), name.len().try_into().unwrap(),
            kind.class() as u32, kind.size as u64, kind.rows as u32,
            self.table.len().try_into().unwrap(), allocated_pages.try_into().unwrap(),
            self.table.slots.len().try_into().unwrap()).unwrap();
        let start = r.name.first as usize;
        ColumnStats {
            id: r.id, name: &name[start..start + r.name.count as usize],
            class: match r.class {
                0 => crate::Class::Saved, 1 => crate::Class::Derived, 2 => crate::Class::Look,
                _ => unreachable!(),
            },
            row_bytes: r.row_bytes as usize, page_rows: r.page_rows as usize,
            live_rows: r.live_rows as usize, allocated_pages: r.allocated_pages as usize,
            page_slots: r.page_slots as usize, pages_copied: r.pages_copied,
            bytes_copied: r.bytes_copied, rows_written: r.rows_written,
            copied_subpages_64: r.copied_subpages_64,
        }''')
    codec.write_text(s)
