"""Capture intermediate inputs on an isolated instrumented copy.

Expected outputs always come from the separately linked unmodified engine.
"""
from pathlib import Path
import shutil


def inputs(src,ref):
    folder=src/'observe'
    folder.mkdir(exist_ok=True)
    for name in ['helpers.rs','index.rs']:
        shutil.copy(ref/name,folder/name)
    module=(ref/'mod.rs').read_text().replace('mod harness;','').replace('use super::*;', 'use exact_engine_api::Node;')
    start=module.index('impl<const DATA: bool')
    end=module.index('/// Project a static',start)
    (folder/'mod.rs').write_text(module[:start]+module[end:])
    body=(ref/'builder.rs').read_text()
    call='self.eval.eval_in(self.plan, r.subject, frames)'
    assert body.count(call)==2
    (folder/'builder.rs').write_text(body.replace(call,'crate::tap('+call+')'))
    shutil.copy('oracle/traversal.rs',src/'traversal.rs')
    with (folder/'mod.rs').open('a') as f:
        print(Path("oracle/observe_scope.rs").read_text(),file=f)
        print('pub fn inspect_modes(plan:&Plan,t:u32)->Vec<(String,String)>{decode_tuple_modes(plan,t)}',file=f)
