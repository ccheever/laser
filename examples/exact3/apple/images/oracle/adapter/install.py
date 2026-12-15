"""Only assemble scratch modules. Test bodies and fixtures stay byte-identical."""
from .entries import calls
from pathlib import Path
import shutil
from .install_fragments import root,fragment
from .session import session
def install(site):
    src=site/'src'
    for module in ['store.rs','tables.rs','pairs.rs','admission.rs']:
        shutil.copyfile(root/module,src/module)
    export=site/'export.rs'
    export.write_text(fragment('export.rs')+'\n'+export.read_text()[export.read_text().index('#[cfg(test)]'):])
    bridge=src/'scene_bridge.rs'
    original=bridge.read_text()
    impl=original[original.index('impl exact_apple_session::LifecyclePublisher'):original.index('fn map_kind')]
    convert=original[original.index('fn convert_tables'):original.index('    let mut base = serde_json')]
    rows=original[original.index('    for row in images {'):]
    rows=rows[:rows.index('if row.kind == 2')]+'k::aim_tint(row.kind,row.tint_role.unwrap_or(0).into()).unwrap(),\n            '+rows[rows.index('row.symbol_rendering,'):]
    bridge.write_text(fragment('bridge.rs')+impl+convert+fragment('project.rs')+rows)
    lib=src/'lib.rs'
    text=lib.read_text().replace('use std::collections::VecDeque;', '''mod k { include!(env!("AIM_ABI")); }
mod store;
mod pairs;
mod tables;''').replace('VecDeque<Pending>', 'store::Queue').replace('VecDeque::new()', 'store::Queue::new()')
    text=text.replace('use exact_apple_session::captured_session::{read, Session};',
        'mod admission; use admission::read; use exact_apple_session::captured_session::Session;')
    text=calls(site,session(text),site.parents[1]/'adapter_out')
    text=text.replace('self.shown==Some(shown)','admission::same(self.shown,shown)')
    text=text.replace('engine.engine.node_generation(target.node) == Some(target.generation)',
                      'admission::live(engine.engine.node_generation(target.node),target.generation)')
    text=text.replace('.is_some_and(|item| item.node.generation == target.generation)',
                      '.is_some_and(|item| k::aim_live(true,target.generation,item.node.generation).unwrap())')
    lib.write_text(text)
