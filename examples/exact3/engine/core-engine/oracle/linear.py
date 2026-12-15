"""Generate the finite sRGB domain with the snapshot 005 libm implementation."""
from pathlib import Path
import json
import struct


def table(words):
    raw = struct.pack('<256I', *words)
    rom = ''.join('\\x%02x' % byte for byte in raw)
    return ('// 256 binary32 sRGB samples. Reproduce with oracle/linear.py.\n'
            'const CE_LINEAR: Slice[u8]=b"' + rom + '"\n')


def source_code():
    return '\n'.join(f.read_text() for f in [
        *sorted(Path('vendor/base/006/libm').glob('*.lsrk')), Path('oracle/srgb/channel.lsrk')])


def channel_cases(words):
    tests = ''
    for i in range(0, 256, 32):
        tests += f'\n@export_abi\nfn test_ce_srgb_{i}() -> bool:\n'
        for j in range(i, i + 32):
            tests += f'\tif ce_srgb({j})!=0x{words[j]:08x}: return false\n'
        tests += '\treturn true\n'
    return tests


def test(c):
    cargo = ['cargo', 'run', '--manifest-path', 'oracle/srgb/Cargo.toml',
             '--quiet', '--release', '--offline', '--locked']
    data = c.run(*cargo)
    rows = [line.split() for line in data.splitlines()]
    assert [int(r[0]) for r in rows] == list(range(256))
    words = [int(r[1], 16) for r in rows]
    assert words == json.loads(Path('oracle/srgb/words.json').read_text())
    distances = [abs(int(x, 16)-int(y, 16)) for _, x, y in rows]
    source = source_code()
    c.build('srgb', source)
    actual = json.loads(c.run('node', 'oracle/srgb/table.js', c.scratch / 'srgb.wasm'))
    assert actual == words
    assert table(actual) == Path('paint/linear.lsrk').read_text()
    tests = channel_cases(words)
    entry = c.replay('srgb', source, tests, [
        ('transfer breakpoint', 'if v<=cut:', 'if v<=offset:'),
        ('linear slope', 'let slope: f32=12.92', 'let slope: f32=12.91'),
        ('power exponent', 'let exponent: f32=2.4', 'let exponent: f32=2.3'),
    ])
    entry['commands'] += [' '.join(cargo), 'node oracle/srgb/table.js srgb.wasm']
    entry.update(channels=len(words), powf_inputs=245, libm_differences=0,
                 platform_differences=sum(d != 0 for d in distances),
                 platform_max_ulp=max(distances))
