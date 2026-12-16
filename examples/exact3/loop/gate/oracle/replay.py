import json
from pathlib import Path


def lit(s):
    return 'b"'+''.join('\\x%02x'%x for x in s.encode())+'"'


def commands():
    for i, (check, build, prepare, plain, combined) in enumerate(json.loads(Path('oracle/commands.json').read_text())):
        n = max(len((build or '').encode()),len(combined.encode()))
        lines = [f'pub fn test_lo_gate_command_{i}() -> bool:',
                 f'var buf: FixedArray[u8,{n}]=fixed_new()',
                 f'let check={lit(check)}',
                 'let needed=lo_gate_build(check:, edit dst: buf.as_mut_slice())']
        if build is None:
            lines.append('if needed!=LO_GATE_NONE: return false')
        else:
            m=len(build.encode())
            lines.extend([f'if needed!={m} or not buf.as_slice().eq_at(0,{lit(build)}): return false',
                          f'if lo_gate_build(check:, edit dst: buf.as_mut_slice().take_mut({m-1}))!={m}: return false'])
        lines.append(f'if lo_gate_prepare(check)!={str(prepare).lower()}: return false')
        for flag, answer in [('false',plain),('true',combined)]:
            lines.extend([f'if lo_gate_text(present: {flag}, prepare: {lit("prep λ")}, check:, edit dst: buf.as_mut_slice())!={len(answer.encode())}: return false',
                          f'if not buf.as_slice().eq_at(0,{lit(answer)}): return false'])
        yield '\n\t'.join(lines+['return true'])+'\n'
