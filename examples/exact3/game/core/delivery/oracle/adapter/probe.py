"""Expose private operations only in the separately built scratch example."""
import os
from pathlib import Path
import subprocess
import sys

out = Path(sys.argv[1])
src = out / 'integrated/game/core/src'
here = Path(__file__).resolve().parent
lib, save, sim, outbox = (src / f for f in ('lib.rs', 'save.rs', 'sim.rs', 'outbox.rs'))
example = src.parent / 'examples/gc_delivery_probe.rs'
before = {p: p.read_bytes() for p in (lib, save, sim, outbox)}
assert not example.exists()
try:
    from skip import owner_probe, registered_probe, detached_probe
    registered_probe(out, lib)
    owner_probe(out, lib)
    detached_probe(out)
    save.write_text(save.read_text().replace('mod lz;', 'pub(crate) mod lz;'))
    with outbox.open('a') as f:
        f.write('\nimpl Outbox { pub(crate) fn probe_history(&self) -> u64 { self.history } }\n')
    with sim.open('a') as f:
        f.write('\npub(crate) fn probe_lifetime() -> Lifetime { Lifetime::new() }\n')
    with lib.open('a') as f:
        f.write((here / 'entries.rs').read_text())
    probe = (here / 'probe.rs').read_text()
    marker = 'impl Data for Custom {'
    assert probe.count(marker) == 1
    probe = probe.replace(marker, marker + """
    fn delivery_custom(
        payload: &[u8],
        read: fn(&[u8]) -> Result<(u8, i32, Vec<u8>, String), data::DecodeError>,
    ) -> Option<Result<Self, data::DecodeError>> {
        Some(read(payload).map(|(tag, v, body, name)| Self(tag, v, body, name)))
    }
""")
    example.write_text(probe.replace(
        'fn main() {', 'fn main() { exact_game_core::gc_delivery_entries();', 1))
    command = ['cargo', 'run', '--offline', '--locked', '-p', 'exact-game-core',
               '--example', 'gc_delivery_probe']
    with (out / 'probe.log').open('w') as log:
        subprocess.run(command, cwd=src.parent, stdout=log, check=True)
    print((out / 'probe.log').read_text(), end='', flush=True)
    binary = Path(os.environ['CARGO_TARGET_DIR']) / 'debug/examples/gc_delivery_probe'
    subprocess.run([sys.executable, here / 'skip.py', out, binary], check=True)
finally:
    example.unlink(missing_ok=True)
    for p, data in before.items():
        p.write_bytes(data)
