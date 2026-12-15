"""The base overlay already linked gc. Replace the outbox and project its fields."""
from pathlib import Path
import os
import sys

root = Path(sys.argv[1]) / 'integrated'
src = root / 'game/core/src'
file = src / 'outbox.rs'
original = file.read_text()
head = original[:original.index('/// What a tick emitted')]
delivery = original[original.index('/// Which ticks'):].replace('through: 0,', 'through: gc::gc_delivery_start_tick(0).unwrap(),')
# Const items keep the external data declaration. Every runtime call
# uses the K export, even for an unregistered cue.
lib = src / 'lib.rs'
lib.write_text('#![feature(core_intrinsics, const_eval_select)]\n#![allow(internal_features)]\n' + lib.read_text())
head = head.replace('DecodeError, Hasher', 'DecodeError')
head = head.replace('pub const fn named(', 'const fn declaration(')
head += """
impl CueKind {
    pub const fn named(name: &'static str) -> Self {
        core::intrinsics::const_eval_select((name,), Self::declaration, Self::runtime)
    }
    fn runtime(name: &'static str) -> Self {
        let kind = gc::gc_cue_kind_named(name.as_bytes()).unwrap();
        assert_eq!(kind.valid, 1);
        Self { id: kind.id, name }
    }
}
"""
for flag in ('false', 'true'):
    head = head.replace('data::decode(&self.payload)', f'materialize(&self.payload, {flag})', 1)
file.write_text(head + delivery + Path(__file__).with_name('outbox.rs').read_text())
for name in ['save.rs', 'save/autosave.rs', 'why.rs', 'sim.rs']:
    path = src / name
    s = path.read_text()
    if name == 'save.rs':
        start = s.index('outbox.messages = crate::data::decode')
        stop = s.index('outbox.digest = p.digest;', start) + len('outbox.digest = p.digest;')
        s = s[:start] + 'outbox.open(p.messages, p.cues, p.digest)?;' + s[stop:]
        s = s.replace('use crate::outbox::{Cue, Message};', '')
    s = s.replace('outbox.messages.', 'outbox.messages().').replace('outbox.cues.', 'outbox.cues().')
    s = s.replace('outbox.borrow().cues.clone()', 'outbox.borrow().cues()')
    path.write_text(s)
for package in ['game/core', 'game/fixtures/drift']:
    for test in (root / package / 'tests').rglob('*.rs'):
        assert test.read_bytes() == (Path(os.environ['RUST_TREE']) / test.relative_to(root)).read_bytes()
with file.open('a') as f:
    f.write(Path(__file__).with_name('order.rs').read_text())
sim = src / 'sim.rs'
s = sim.read_text()
begin = s.index('let (messages, cues) = self.world.outbox.get_mut().take(confirmed);')
end = s.index('        Ok(out)', begin) + len('        Ok(out)')
sim.write_text(s[:begin] + '''let through = if seeded { 0 } else { delivery.through };
        let order = self.world.outbox.get_mut().order(confirmed, through, policy);
        let (messages, cues) = self.world.outbox.get_mut().take(confirmed);
        delivery.through = delivery.through.max(confirmed);
        if sealed {
            return Ok(Vec::new());
        }
        Ok(crate::outbox::project(order, messages, cues))''' + s[end:])
