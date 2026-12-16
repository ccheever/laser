"""Install session handles in place of Rust edge arrays and allocator copies."""
import re
from pathlib import Path


def install(src, replace):
    lib = src/'lib.rs'
    flags=(Path(__file__).parent.parent/'flags.rs').read_text()
    build=src.parent/'build.rs'
    build.write_text(build.read_text().replace('fn main() {','fn main() { game_arithmetic();')+flags)
    s = lib.read_text().replace('gs_schema_base(0, C::LIST.0, C::INDEX)',
                                'gs_schema_base(0, C::LIST.0, C::INDEX, cfg!(store_wrapping))')
    s = s.replace('        let bases = Rc::new(std::cell::RefCell::new(bases));', '''
        let bases = Rc::new(std::cell::RefCell::new(bases));
        for (slot, column) in columns.iter_mut().enumerate() {
            column.binding = Some((bases.clone(), slot as u32));
        }''')
    s = s.replace('self.columns[slot].fallback\n','self.columns[slot].fallback()\n')
    s = s.replace('column.fallback.map(', 'column.fallback().map(')
    s = replace(s,'    /// Indexes ever allocated.', '    shared: Rc<Shared>,',
                '    allocator: k::GsAllocator,\n')
    s = replace(s,'            len: 0,','            shared,',
                '            allocator: k::GsAllocator { alive: 1, ..Default::default() },\n')
    s = replace(s,'impl Store {\n    fn allocator_state(', '#[allow(unused_imports, dead_code)]','')
    s = s.replace('        let mut allocator = self.allocator_state();\n','')
    s = s.replace('        self.publish_allocator(allocator);\n','')
    s = s.replace('gs_allocator_request(&allocator)', 'gs_allocator_request(&self.allocator)')
    s = s.replace('gs_allocator_spawn(&mut allocator,', 'gs_allocator_spawn(&mut self.allocator,')
    # Obtain the typed place first. If its preparation unwinds, no allocator
    # edit is visible. Keep the generation unchanged under the injected fault.
    s = replace(s,'        let next = k::gs_allocator_despawn(', '        true\n    }','''
        let ptr = if keep { None } else { Some(self.generations.write(entity.index).cast::<u32>()) };
        let next = k::gs_allocator_despawn(&mut self.allocator, entity.index, entity.generation, keep).unwrap();
        // SAFETY: the generation is live and the store is held exclusively.
        if let Some(p) = ptr { unsafe { *p = next }; }
''')
    lib.write_text(s+'''
type Schema = Rc<std::cell::RefCell<schema::host::Session>>;

fn schema_edge(schema: &Schema, slot: u32) -> Option<usize> {
    match schema.borrow_mut().gs_schema_edge(0, slot).unwrap() {
        u64::MAX => None,
        index => Some(index as usize),
    }
}
''')
    col = src/'column.rs'
    t = col.read_text().replace('pub(crate) fallback: Option<usize>', 'pub(crate) binding: Option<(crate::Schema, u32)>')
    t = t.replace('fallback: None,','binding: None,')
    col.write_text(t+'''
impl Column {
    pub(crate) fn fallback(&self) -> Option<usize> {
        let (schema, slot) = self.binding.as_ref()?;
        crate::schema_edge(schema, *slot)
    }
}
''')
    holds = src/'holds.rs'
    holds.write_text(holds.read_text().replace('.fallback.is_some()', '.fallback().is_some()')
                     .replace('.fallback\n', '.fallback()\n'))
    capture = src/'capture.rs'
    t = capture.read_text().replace('    fallbacks: Vec<Option<usize>>,\n','')
    t = t.replace('            fallbacks: self.columns.iter().map(|c| c.fallback).collect(),\n','')
    t = replace(t,'        for (column, &fallback)', '        Store {','''
        for (slot, column) in columns.iter_mut().enumerate() {
            column.binding = Some((capture.bases.clone(), slot as u32));
        }
''')
    t = t.replace('.zip(&capture.fallbacks)\n            .map(|((c, t), f)| (c, t, *f))',
                  '.enumerate()\n            .map(|(i, (c, t))| (c, t, crate::schema_edge(&capture.bases, i as u32)))')
    t = t.replace('c.fallback.map_or(', 'c.fallback().map_or(')
    t = replace(t,'            len: capture.len,', '            shared,','''
            allocator: crate::k::GsAllocator { generations: 0, alive: 1, len: capture.len,
                free: capture.free, lowest: 0, retired: capture.retired },
''')
    assert 'capture.fallbacks' not in t
    capture.write_text(t)
    for name in ['lib','capture','staged','lending']:
        p = src/(name+'.rs')
        p.write_text(re.sub(r'\b(self(?:\.store)?)\.(len|lowest|free|retired)\b(?!\()',r'\1.allocator.\2',p.read_text()))
