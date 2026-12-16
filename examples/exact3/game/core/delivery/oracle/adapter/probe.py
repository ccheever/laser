"""Expose private operations only in the separately built scratch example."""
import os
from pathlib import Path
import subprocess
import sys

out = Path(sys.argv[1])
src = out / 'integrated/game/core/src'
here = Path(__file__).resolve().parent
lib, save, sim = (src / f for f in ('lib.rs', 'save.rs', 'sim.rs'))
example = src.parent / 'examples/gc_delivery_probe.rs'
before = {p: p.read_bytes() for p in (lib, save, sim)}
assert not example.exists()
try:
    from skip import owner_probe, registered_probe, detached_probe
    detached_probe(out, lib)
    registered_probe(out, lib)
    owner_probe(out, lib)
    save.write_text(save.read_text().replace('mod lz;', 'pub(crate) mod lz;'))
    with sim.open('a') as f:
        f.write('\npub(crate) fn probe_lifetime() -> Lifetime { Lifetime::new() }\n')
    with lib.open('a') as f:
        f.write((here / 'entries.rs').read_text())
    example.write_text((here / 'probe.rs').read_text().replace(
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
