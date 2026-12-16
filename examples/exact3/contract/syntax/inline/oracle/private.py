"""Expose unchanged private reference functions to the vector driver only."""
import os,re,json
from pathlib import Path
src=Path(os.environ['RUST_TREE'])/'contract/syntax/src/inline'
def fn(module,name):
    s=(src/f'{module}.rs').read_text()
    start=re.search(r'(?m)^(?:pub\(super\) )?fn '+name+r'\(',s).start()
    return s[start:s.index('\n}',start)+2]
v=(src/'tests.rs').read_text()
gated=json.loads(re.search(r'let gated = crate::parse\(\s*(".*"),',v)[1])
assert gated==(Path(os.environ['group'])/'oracle/device.txt').read_text()
out=[f'#[path={json.dumps(str(src/"routes.rs"))}] mod reference;', 'use std::collections::BTreeMap;']
for module,names in [('use_node','discarded_slots renders_fill split_slot_children needs_rename computed'),('vnext','mounts arm_gate')]:
    for name in names.split():
        out.append(fn(module,name).replace('pub(super) fn','fn'))
Path('private.rs').write_text('\n'.join(out))
