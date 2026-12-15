"""Install a producer bridge in the disposable workspace only."""
from pathlib import Path
import re,os
here=Path(__file__).resolve().parent
def install(src):
    p=src/'faults.rs'
    p.write_text(p.read_text().split('#[cfg(all(debug_assertions, not(exact_baked_shaders)))]')[0]+(here/'faults.rs').read_text())
    p=src/'producer.rs'
    s=p.read_text().replace('cfg!(debug_assertions) && self.faults & 1 << fault as u64 != 0','g3_native::g3_solids_fault(self.faults,fault as u32,cfg!(debug_assertions)).unwrap()')
    s=s[:s.index('/// What a view')]+s[s.index('/// The producer that draws'):]
    s=s.replace('    fits: Vec<Fit>,','    fits: Vec<u32>,\n    control:[u32;11],').replace('            fits: Vec::new(),','            fits: vec![0],\n            control,')
    s=s.replace('        Solids {\n            shape_order:', '        let mut control=[0;11];\n        assert!(k::g3_solids_new(&mut control).unwrap());\n        Solids {\n            shape_order:').replace('draw_sky: true,','draw_sky:control[10]!=0,').replace('mip_grad_scale: 1.0,','mip_grad_scale:f32::from_bits(control[6]),').replace('anisotropy: 1,','anisotropy:control[7] as u8,')
    s=s.replace('self.drawn.is_none(),','k::g3_solids_open(self.drawn.is_some()).unwrap(),')
    s=s.replace('use crate::cascade::Parts;','use crate::cascade::Parts;\nuse g3_native as k;')
    p.write_text(s)
    p=src/'producer_config.rs'
    p.write_text((here/'config.rs').read_text()+p.read_text()[p.read_text().index('solids_config!((),'):])
    p=src/'shapes.rs'
    p.write_text(p.read_text().replace('    fn words(&self)', '    pub(crate) fn words(&self)'))
    p=src/'models.rs'
    s=p.read_text()
    assert s.count('            shape_order,\n')==2
    p.write_text(s.replace('            shape_order,\n','            shape_order,\n            control,\n'))
    return ['faults.rs','producer.rs','producer_config.rs']

def scenes(run,work,game):
    trace=work/'producer-entries.tsv'
    trace.unlink(missing_ok=True)
    os.environ['G3_PRODUCER_ENTRIES']=str(trace)
    try:
        out=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite','--','example::','steady::','overrides::','light::','cascades::','cover::','--test-threads=2',cwd=game,merged=True)
    finally:
        del os.environ['G3_PRODUCER_ENTRIES']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+)(?: - should panic)? \.\.\. ok$',out)}
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert len(entries)>=20 and all(entries.values()),[name for name,v in entries.items() if not v]
    assert {'g3_solids_fault','g3_solids_inject','g3_solids_fault_text','g3_solids_new','g3_solids_shape','g3_solids_material','g3_solids_fit','g3_solids_publish_fit'}<=set().union(*entries.values())
    return dict(passed=len(entries),entries={k:sorted(v) for k,v in sorted(entries.items())})
