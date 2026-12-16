"""Use the pinned Anchors type and the two primary anchor edits of Input."""
from pathlib import Path
import os

core = Path(os.environ['RUST_TREE'])/'game/core/src'
src = (core/'input.rs').read_text()
first = src.index('pub(crate) struct ContactAnchor(')
record = src[src.rindex('#[derive',0,first):src.index(';\n',first)+2]
start = src.index('if pointer.phase == PointerPhase::Down {\n', src.index('let contacts = &mut self.pending.contacts;'))
end = src.index('if matches!(pointer.phase, PointerPhase::Up | PointerPhase::Cancel)', start)
down = src[start:end]
lift = src[src.index('self.anchors\n',end):src.index('\n                }\n                InputKind::Arguments',end)]
Path('anchor_types.rs').write_text(record + '\n#[path = "'+str(core/'input/contacts.rs')+'"]\nmod contacts;\n' +
    'impl Fixture { fn primary(&mut self, player: Player, pointer: Pointer) {\n' + down +
    src[end:src.index('{',end)+1] + '\n' + lift + '\n} }\n')
