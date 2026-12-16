"""The base overlay already linked gc. Replace the outbox and project its fields."""
from pathlib import Path
import os
import sys
import subprocess

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from owner import build
from registered import build as build_records

root = Path(sys.argv[1]) / 'integrated'
src = root / 'game/core/src'
subprocess.run([sys.executable, Path(__file__).with_name('reader.py'), sys.argv[1]], check=True)
(src / 'save/lz.rs').write_bytes(Path(__file__).with_name('lz.rs').read_bytes())
subprocess.run([sys.executable, Path(__file__).with_name('records.py'), sys.argv[1]], check=True)
binding = build(root.parent)
records = build_records(root.parent)
with (src / 'lib.rs').open('a') as lib:
    lib.write(f'''
#[allow(unsafe_code, unused_imports, dead_code)]
mod registered {{
    #[link(name = "delivery_data", kind = "static")]
    extern "C" {{}}
    include!(r#"{records}"#);
}}
#[allow(unsafe_code, unused_imports, dead_code)]
mod pending {{
    #[link(name = "pending", kind = "static")]
    extern "C" {{}}
    include!(r#"{binding}"#);
}}
''')
file = src / 'outbox.rs'
original = file.read_text()
head = original[:original.index('/// What a tick emitted')]
delivery = original[original.index('/// Which ticks'):].replace('through: 0,', 'through: gc::gc_delivery_start_tick(0).unwrap(),')
head = head.replace('self, fnv1a, DecodeError, Hasher', 'self, DecodeError')
head = head.replace('fnv1a(name.as_bytes())', 'gc_names::named(name)')
head += '\nextern crate gc_names;\n'
assert head.count(', Data)]') == 3
head = head.replace(', Data)]', ', exact_game_derive::DeliveryData)]')
head += Path(__file__).with_name('declaration.rs').read_text()
head += Path(__file__).with_name('registered.rs').read_text()
for flag in ('false', 'true'):
    head = head.replace('data::decode(&self.payload)', f'materialize(&self.payload, {flag})', 1)
file.write_text(head + delivery + Path(__file__).with_name('typed.rs').read_text() + Path(__file__).with_name('outbox.rs').read_text())
for name in ['save.rs', 'save/autosave.rs', 'why.rs', 'sim.rs']:
    path = src / name
    s = path.read_text()
    if name == 'save.rs':
        start = s.index('outbox.messages = crate::data::decode')
        stop = s.index('outbox.digest = p.digest;', start) + len('outbox.digest = p.digest;')
        s = s[:start] + 'outbox.open(p.messages, p.cues, p.digest)?;' + s[stop:]
        s = s.replace('use crate::outbox::{Cue, Message};', '')
        before = """w.section(|w| outbox.messages.encode(w));
        w.section(|w| outbox.cues.encode(w));
        w.u64(outbox.digest);"""
        assert s.count(before) == 1
        s = s.replace(before, """let (messages, cues, emitted) = outbox.checkpoint();
        w.section(|w| w.raw(&messages));
        w.section(|w| w.raw(&cues));
        w.u64(emitted);""")
    if name == 'save/autosave.rs':
        s = s.replace('use crate::data::{Data, DecodeError,', 'use crate::data::{DecodeError,')
        before = """let mut w_msg = Writer::new();
        outbox.messages.encode(&mut w_msg);
        let mut w_cues = Writer::new();
        outbox.cues.encode(&mut w_cues);
        let outbox_digest = outbox.digest;"""
        assert s.count(before) == 1
        s = s.replace(before, "let (messages, cues, outbox_digest) = outbox.checkpoint();")
        s = s.replace("messages: w_msg.into_bytes(),", "messages,").replace("cues: w_cues.into_bytes(),", "cues,")
    s = s.replace('outbox.messages.', 'outbox.messages().').replace('outbox.cues.', 'outbox.cues().')
    s = s.replace('outbox.borrow().cues.clone()', 'outbox.borrow().cues()')
    s = s.replace('outbox.digest', 'outbox.digest()').replace('outbox.borrow().digest', 'outbox.borrow().digest()')
    path.write_text(s)
checkpoints = src / 'checkpoints.rs'
text = checkpoints.read_text()
before = '*self.world.outbox.get_mut() = state.outbox.clone();'
assert text.count(before) == 1
checkpoints.write_text(text.replace(before, 'self.world.outbox.get_mut().clone_from(&state.outbox);'))
for package in ['game/core', 'game/fixtures/drift']:
    for test in (root / package / 'tests').rglob('*.rs'):
        assert test.read_bytes() == (Path(os.environ['RUST_TREE']) / test.relative_to(root)).read_bytes()
with file.open('a') as f:
    f.write(Path(__file__).with_name('order.rs').read_text())
sim = src / 'sim.rs'
s = sim.read_text().replace(
    'if policy == Policy::Staged || (sealed && !work.fault(Fault::ForkTakes)) {',
    'if sealed && !work.fault(Fault::ForkTakes) {',
)
assert 'if policy == Policy::Staged ||' not in s
begin = s.index('let (messages, cues) = self.world.outbox.get_mut().take(confirmed);')
end = s.index('        Ok(out)', begin) + len('        Ok(out)')
sim.write_text(s[:begin] + '''let through = if seeded { 0 } else { delivery.through };
        let (plan, order) = self.world.outbox.get_mut().order(confirmed, through, policy);
        if plan.retain != 0 {
            return Ok(Vec::new());
        }
        let (messages, cues) = self.world.outbox.get_mut().take(confirmed);
        delivery.through = if seeded { delivery.through.max(plan.through) } else { plan.through };
        if sealed {
            return Ok(Vec::new());
        }
        Ok(crate::outbox::project(order, messages, cues))''' + s[end:])
