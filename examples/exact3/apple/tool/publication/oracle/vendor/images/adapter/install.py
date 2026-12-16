"""Only assemble scratch modules. Test bodies and fixtures stay byte-identical."""
from .entries import calls
from pathlib import Path
import shutil
from .install_fragments import root,fragment
from .session import session
def install(site):
    src=site/'src'
    for module in ['store.rs','tables.rs','pairs.rs','admission.rs','entry_host.rs','input.rs']:
        shutil.copyfile(root/module,src/module)
    export=site/'export.rs'
    export.write_text(fragment('export.rs')+'\n'+export.read_text()[export.read_text().index('#[cfg(test)]'):])
    bridge=src/'scene_bridge.rs'
    original=bridge.read_text()
    impl=original[original.index('impl exact_apple_session::LifecyclePublisher'):original.index('fn map_kind')]
    convert=original[original.index('fn convert_tables'):original.index('    let mut base = serde_json')]
    rows=original[original.index('    #[cfg(exact_vectors)]\n    for row in vectors'):]
    bridge.write_text(fragment('bridge.rs')+impl+convert+fragment('project.rs')+rows)
    lib=src/'lib.rs'
    text=lib.read_text().replace('use std::collections::VecDeque;', '''mod k { include!(env!("AIM_ABI")); }
mod store;
mod pairs;
mod entry_host;
mod input;
mod tables;''').replace('VecDeque<Pending>', 'store::Queue').replace('VecDeque::new()', 'store::Queue::new()')
    text=text.replace('use exact_apple_session::captured_session::{read, Session};',
        'mod admission; use admission::read; use exact_apple_session::captured_session::Session;')
    text=text.replace('enum Pending {','#[cfg_attr(test,derive(Clone))]\nenum Pending {')
    text=calls(site,session(text),site.parents[1]/'adapter_out')
    text=text.replace('self.shown==Some(shown)','admission::same(self.pending.shown(),shown)')
    text=text.replace('    shown: Option<ShownIdentity>,','    #[cfg(test)] shown: Option<ShownIdentity>,').replace('            shown: None,','            #[cfg(test)] shown: None,')
    text=text.replace('s.shown.is_some()', 's.pending.shown().is_some()').replace('s.shown = Some(*raw);','s.pending.remember(*raw); #[cfg(test)] {s.shown=s.pending.shown();}')
    lib.write_text(text)
