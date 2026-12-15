"""Instrument only the reader and site providers of resolve_vector_paint."""
import json
from pathlib import Path
import struct
from sides import literal
from stack import driver


def capture(c):
    fixture = Path('oracle/ancestors.rs').read_text()
    probe = c.scratch / 'ancestors.rs'
    stock = (c.rust / 'engine/core-engine/src/border.rs').read_text()
    bridge = Path('oracle/adapter/border.rs').read_text()

    def compare(body, flags, prefix=''):
        start = body.index('pub(super) struct VectorPaintData')
        end = body.index('#[cfg(exact_vectors)]', start)
        probe.write_text(fixture.replace('// PINNED_METHOD', prefix + body[start:end]))
        return driver(c, probe, flags)

    original = compare(stock, [])
    prefix = bridge[bridge.index('fn paint_failure('):bridge.index('pub(super) fn paint<')]
    flags = ['--extern', f'ce_bindings={c.scratch / "libce_bindings.rlib"}', '-L', c.abi, '-lstatic=paint']
    assert compare(bridge, flags, prefix) == original
    return original


def tests():
    data = bytearray()
    for line in Path('oracle/ancestors.jsonl').read_text().splitlines():
        header, rows, calls, status, result = json.loads(line)
        data += bytes(header)
        for row in rows:
            data += bytes(row)
        data += struct.pack('<I', calls) + bytes([status]) + bytes(result)
    assert len(data) == 56*256
    return Path('oracle/ancestors_test.lsrk').read_text().replace('CE_CHAIN_ROWS', literal(data))
