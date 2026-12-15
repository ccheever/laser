"""Compare the stock native-only method at the displayed-target boundary."""
from pathlib import Path
import json
import os
import struct
from sides import literal


def capture(c, adapted=False):
    code = (c.rust / 'engine/core-engine/src/lib.rs').read_text()
    start = code.index('    pub fn set_native_intrinsic(')
    stop = code.index('    /// Set the display grid', start)
    fixture = Path('engine/oracle/measure.rs').read_text()
    flags = []
    method = code[start:stop]
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        fixture += '\nmod ce_bindings { include!(env!("CE_BINDINGS")); }\n'
        flags = ['-Awarnings', '-L', c.abi, '-lstatic=lifecycle']
        method = method[:method.index('        if self.view.status.in_flight()')]
        method += Path('oracle/adapter/measure.rs').read_text()
    source = c.scratch / ('ce_measure_k.rs' if adapted else 'ce_measure.rs')
    source.write_text(fixture.replace('    // PINNED_METHOD', method))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    c.run(compiler, '--edition=2021', *flags, source, '-o', source.with_suffix(''))
    return c.run(source.with_suffix(''))


def tests():
    rows = Path('engine/oracle/measure.jsonl').read_text().splitlines()
    data = b''.join(struct.pack('<IIIBB', *json.loads(line)) for line in rows)
    return f"""
@export_abi
fn test_ce_measure_rows() -> bool:
	facets fuel
	let data={literal(data)}
	for i in 0..<{len(rows)}:
		let at=14*i
		if not ce_test_measure(mask:data.read_u32_le(at),width:data.read_u32_le(at+4),height:data.read_u32_le(at+8),reject:data[at+12]!=0,expected:as_u32(data[at+13])): return false
	return true
"""
