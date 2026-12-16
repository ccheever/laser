"""Negative controls for the mutation archive. No K recompilation."""
import os
from pathlib import Path
from unittest.mock import patch

import audit
import mutation_inputs as mi

PINS = Path('oracle/mutation-pins.tsv')


def run():
    pins = {row['file']: row for row in audit.records(PINS)}
    mi.verify(pins)
    rejected = []

    def expect(label, changed, reason):
        try:
            mi.verify(changed)
        except AssertionError as err:
            if not err.args or err.args[0][0] != reason:
                raise
            rejected.append(label)
        else:
            raise AssertionError('accepted invalid archive: ' + label)

    # Recompute a *consistent* key under another compiler. Merely editing
    # the compiler column would also invalidate the ordinary hash.
    other = '0' * 40 if os.environ['K_PIN'] != '0' * 40 else '1' * 40
    with patch.dict(os.environ, K_PIN=other):
        other_pins = {n: mi.receipt(n, mi.inputs(mi.mode_for(n)),
                                    Path('oracle', n+'.tsv').read_bytes()) for n in pins}
    for name in pins:
        expect('compiler/'+name, {**pins, name: other_pins[name]}, 'foreign compiler')

    # Simulate modified bytes, even for a vendor module outside the joined
    # portable program. Preserve the original files throughout the run.
    read = Path.read_bytes
    for filename in ('vendor/scene/producer.lsrk', 'vendor/apple/revision.lsrk',
                     'vendor/engine/api/types.lsrk', 'oracle/private.lsrk',
                     'oracle/budget.rs', 'oracle/exports.tsv', 'oracle/runtime.tsv',
                     'oracle/fast.py', 'owner.lsrk', 'oracle/admission.lsrk.tsv'):
        def altered(path):
            return read(path) + (b'\n' if str(path) == filename else b'')
        with patch.object(Path, 'read_bytes', altered):
            expect(filename, pins, 'stale sweep')
    return rejected


if __name__ == '__main__':
    print(run())
