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

edits = {f'M{i}': spec for i, spec in enumerate(guards, 1)}
edits.update({
    'N2': ('value', 's.read_u32_le(1)>67108864', 's.read_u32_le(1)>=67108864'),
    'N5': ('native_props', 'if c<32: return CE_BAD', 'if c<31: return CE_BAD'),
    'N6': ('locale', ' or m==11) and d==31', ') and d==31'),
    'N12': ('strings', 'as_u64(n)*(as_u64(n)+1)/2>limit', 'as_u64(n)*(as_u64(n)+1)/2>=limit'),
})
if __name__ == '__main__':
    from os import environ
    Path(environ['S'], 'expected-guards').write_text(' '.join(edits))
    for label, (module, old, new) in edits.items():
        if len(sys.argv)>1 and label not in sys.argv[1:]:
            continue
        file = module + '.lsrk'
        source = Path(file).read_text()
        assert source.count(old) == 1, old
        result = replay(file, source.index(old), old, new)
        print(label, module, result, flush=True)
        if result == 'SURVIVED':
            sys.exit(1)
