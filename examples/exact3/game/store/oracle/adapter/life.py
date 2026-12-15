"""Lend mask words and stamps. Rust keeps the initialized column storage."""


def life(src, stock, replace, body):
    def read(name):
        return (stock/(name + '.rs')).read_text()

    def write(name, text):
        (src/(name + '.rs')).write_text(text)

    s = read('lib')
    s = s.replace('self.alive.has(entity.index) && self.generation(entity.index) == entity.generation', '''
        let live = self.alive.has(entity.index);
        let g = if live { self.generation(entity.index) } else { 0 };
        k::gs_allocator_matches(g, entity.generation, live).unwrap()''')
    s = replace(s, '        let index = if self.free > self.retired', '        // SAFETY (both)', '''
        let mut allocator = self.allocator_state();
        let from = k::gs_allocator_request(&allocator).unwrap();
        let candidate = if from == u32::MAX { from } else { self.first_free(from) };
        let index = k::gs_allocator_spawn(&mut allocator, candidate).unwrap();
        if index == u32::MAX { panic!("fewer than 2^32 entities"); }
        self.publish_allocator(allocator);
''')
    s = replace(s, '        if !self.shared.work.fault(Fault::KeepGeneration)', '        true\n    }', '''
        let mut allocator = self.allocator_state();
        let keep = self.shared.work.fault(Fault::KeepGeneration);
        let next = k::gs_allocator_despawn(&mut allocator, entity.index, entity.generation, keep).unwrap();
        if !keep {
            // SAFETY: the alive check validated the generation row under the whole store hold.
            unsafe { *self.generations.write(entity.index).cast::<u32>() = next };
        }
        self.publish_allocator(allocator);
''')
    s += '''
impl Store {
    fn allocator_state(&self) -> k::GsAllocator {
        k::GsAllocator { generations: 0, alive: 1, len: self.len, free: self.free,
                         lowest: self.lowest, retired: self.retired }
    }

    fn publish_allocator(&mut self, a: k::GsAllocator) {
        (self.len, self.free, self.lowest, self.retired) = (a.len, a.free, a.lowest, a.retired);
    }
}
'''
    write('column', replace(read('column'), '            let absent = !word', '\n        }\n    }', '''
            let answer = crate::k::gs_column_absent(index, word).unwrap();
            index = answer as u32;
            if answer >> 32 == 0 { return index; }'''))
    write('staged', replace(read('staged'), '        let reused = if skip', '        if to.try_reserve', '''
        let plan = crate::k::gs_upcoming(self.len, self.free, self.retired, n, skip).unwrap();
        if (plan.first, plan.count) == (u32::MAX, u32::MAX) { return false; }
        let (reused, end) = (plan.first, self.len + plan.count);
'''))
    write('marks', read('marks').replace('*present || !self.work().fault(Fault::SkipEntityDeaths)',
        'crate::k::gs_life_visible(*present, self.work().fault(Fault::SkipEntityDeaths)).unwrap()'))

    m = replace(read('column/marks'), '            while let Some(word)', '            let (column, since)', '''
            let row = crate::k::gs_marked_next(&mut self.words, self.w as u32).unwrap();
            if row != u32::MAX {
                self.w = row as usize / 64;
                let index = self.base as u32 | row;
                return Some((index, self.column.has(index)));
            }
''')
    m = body(m, 'marked_rows', '''
        let (mut words, [now, before]) = ([0; 8], &side.recent);
        for (w, marks) in side.marks.chunks_exact(64).enumerate().take(8) {
            let mut probes = [0];
            let every = self.work().fault(Fault::ProbeEveryMark);
            // SAFETY: Cell<u64> is transparent and every stamp is initialized.
            // This single-threaded, synchronous call cannot reenter or write
            // any stamp. The loan ends before work is charged.
            let stamps = unsafe { std::slice::from_raw_parts(marks.as_ptr().cast::<u64>(), 64) };
            words[w] = crate::k::gs_marked_word(stamps, now[w].get(), before[w].get(),
                side.from[0].get(), side.from[1].get(), side.floor.get(), since, every,
                &mut probes).unwrap();
            self.work().add(Count::RowMarksProbed, probes[0]);
        }
        words''')
    m = replace(m, '            let first = words.iter().position', '        })', '''
            let span = crate::k::gs_marked_span(&words).unwrap();
            let first = span.first as usize;
            (span.count != 0).then_some((page, first..first + span.count as usize))
''')
    write('column/marks', m)
    return s
