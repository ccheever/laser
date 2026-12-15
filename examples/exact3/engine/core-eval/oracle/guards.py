"""Reproduce each independent mutation in audit 2 in the committed-vector suite."""
from pathlib import Path
import sys

sys.dont_write_bytecode = True
from recheck import replay

guards = [
    ('bounds', 'parent.bytes>67108864', 'parent.bytes>67108865'),
    ('bounds', 'parent.nodes>16777216', 'parent.nodes>16777217'),
    ('expressions', 'as_u64(m)>67108864', 'as_u64(m)>67108865'),
    ('callback', 'if f.fuel>65536:', 'if f.fuel>65537:'),
    ('locale', 'offset<=1080.0', 'offset<1080.0'),
    ('calls', 'as_i64(y)-as_i64(x)', 'as_i64(x)-as_i64(y)'),
    ('lib', ' or err==16', ''),
    ('strings', 'if as_u64(s.len)>limit:', 'if false:'),
    ('native_props', 'for i in 0..<4:', 'for i in 0..<3:'),
    ('wire', 'args[2]>=16777216', 'args[2]>=16777217'),
    ('bounds', 'if child.bytes>0xffffffffffffffff-parent.bytes: parent.bytes=0xffffffffffffffff\n\telse: parent.bytes+=child.bytes',
     'parent.bytes+=child.bytes'),
    ('calls', 'if n>67108864: return 10', 'if n>67108865: return 10'),
]

for i, (module, old, new) in enumerate(guards, 1):
    file = module + '.lsrk'
    source = Path(file).read_text()
    assert source.count(old) == 1, old
    result = replay(file, source.index(old), old, new)
    print('M' + str(i), module, result, flush=True)
    if result == 'SURVIVED':
        sys.exit(1)
