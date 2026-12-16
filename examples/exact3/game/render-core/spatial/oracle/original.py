"""Expose private queue operations from the pin without rewriting their bodies."""


import os
from pathlib import Path
import runpy


def prepare(work, src):
    text = (src / 'spatial.rs').read_text()
    pending = text[text.index('#[derive(Default)]\nstruct Pending'):text.index('pub(crate) struct Spatial')]
    methods = text[text.index('    pub fn queue('):text.index('    pub fn evaluate(')]
    with (work / 'original.rs').open('a') as out:
        out.write(pending + '''
#[derive(Default)]
struct Spatial {
    pending: Vec<Pending>,
    changed: Vec<u32>,
    settle: [Vec<u32>; 2],
}
impl Spatial {
''' + methods + '}\n')
        # Only the sort word and slot of Entry are read by the observer.
        boxes = text[text.index('/// A chunk is usually'):text.index('#[derive(Default)]\nstruct Pending')]
        out.write('struct Entry((u64,), u32);\n')
        order = (src / 'order.rs').read_text()
        out.write(next(line for line in order.splitlines() if 'const CHUNK:' in line)+'\n')
        out.write(boxes)
        store = (src/'spatial/store.rs').read_text()
        sync = store[store.index('    pub(crate) fn sync_spatial('):store.index('    pub(crate) fn semantic(')]
        template = Path(__file__).with_name('sync_reference.rs').read_text()
        (work/'requests.rs').write_text(template.replace('// INSERT SYNC', sync))
        here = Path(__file__).parent
        workload = (here/'path_bench.rs').read_text()
        (work/'stock.rs').write_text(boxes + workload)
        adapted = boxes[:boxes.index('impl Band {')] + boxes[boxes.index('#[cfg(all(test, debug_assertions))]'):]
        adapted = adapted[:adapted.index('    pub fn touch(')] + (here/'observer.rs').read_text() + adapted[adapted.index('    #[inline]'):]
        adapted = adapted[:adapted.index('            let ends_before')] + (here/'filter.rs').read_text() + adapted[adapted.index('        }\n        spans.clear()'):]
        adapted += workload
        if os.environ.get('RC_SPATIAL_TRIAL') == '1':
            adapted = runpy.run_path(str(here/'trial.py'))['adapt'](work,adapted)
        (work/'port.rs').write_text(adapted)
        (work/'geometry_bridge.rs').write_text((here/'geometry.rs').read_text().replace('crate::rc_native','crate::k'))
