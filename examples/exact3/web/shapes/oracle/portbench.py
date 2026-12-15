"""Drive original and linked functions with identical plan and callback facts."""
from pathlib import Path
import os,shutil
from overlay import arms
from patch import factories
from bench import benchmark

def measure(work,run,pins):
    root=Path(os.environ['RUST_TREE'])/'web/src'
    src=Path('oracle/edges.rs').read_text().split('#[path = "view-arms.rs"]')[0]
    src=src.replace('mod observe;','').replace('pub data_regions: bool,','pub data_regions: bool, pub emitted_component_defs:std::collections::BTreeSet<u32>,')
    src=src.replace('pub flat: bool,','''pub turns:bool,pub guarded_resource:bool,pub component_def:Option<(u32,u32,u32,u32)>,
        pub component_def_has_actions:bool,pub component_def_has_slot:bool,pub flat:bool,''')
    src=src.replace('pub slots: Vec<Local>,','pub component_slots:Vec<Slot>, pub slots:Vec<Local>,')
    (work/'support.rs').write_text(src.replace('#![allow(dead_code)]',''))
    s=(root/'shapes.rs').read_text()
    (work/'view.rs').write_text((work/'view.rs').read_text()+'\nimpl ViewFunctions{\n'+s[s.index('    pub fn declare_named('):s.index('    pub fn callback(')]+'}\n')
    for name in ['component_factories.rs','view-arms.rs']:
        shutil.copy(root/name,work/name)
    shutil.copy(root/'view-arms.rs',work/'original.rs')
    def cut(file,start):
        code=(work/'component_factories.rs').read_text()
        (work/file).write_text('use super::*;\n'+code[code.index(start):code.index('/// Emit one curried')])
    cut('reference.rs','fn def_has_slot(')
    factories(work,False)
    cut('linked.rs','fn layout(')
    arms(work,False)
    shutil.copy('oracle/portbench.rs',work)
    run('rustc','--edition=2021','-O',work/'portbench.rs','-L',work,'-lstatic=shapes','-o',work/'portbench',
        env=dict(os.environ,BINDINGS=str(work/'shapes.rs')))
    for task in ('arms400','factory400'):
        os.environ['WEB_SHAPES_BENCH']=task
        benchmark(work/'portbench',pins,task)
