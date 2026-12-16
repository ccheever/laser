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


def policy():
    yield Path('oracle/state.lsrk').read_text()
    for i, (op,*values) in enumerate(json.loads(Path('oracle/policy.json').read_text())):
        if op=='discovery':
            seconds,ns,expected=values
            expr=f'lo_gate_discovery(seconds: {seconds}, nanos: {ns})=={expected}'
        elif op=='interrupted':
            expr=f'lo_gate_interrupted({lit(values[0])})=={str(values[1]).lower()}'
        elif op=='build_files':
            expr=f'lo_gate_build_files()=={values[0]}'
        else:
            if op=='busy':
                fields='cpu wall success calls class misses passed seconds waiting measured receipts'
                fn='lo_gate_busy_case'
            else:
                assert op=='deps'
                fields='limit count fullest callbacks exists'
                fn='lo_gate_count_case'
            assert len(fields.split())==len(values)
            expr=fn+'('+', '.join(f'{k}: {str(v).lower()}' for k,v in zip(fields.split(),values))+')'
        yield f'pub fn test_lo_gate_policy_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n'


def paths():
    for i,(text,expected) in enumerate(json.loads(Path('oracle/paths.json').read_text())):
        n=len(expected.encode())
        yield f'''pub fn test_lo_gate_path_{i}() -> bool:
	facets no_gc, fuel
	var buf: FixedArray[u8,{max(1,n)}]=fixed_new()
	let n=lo_gate_relative(s: {lit(text)}, edit dst: buf.as_mut_slice())
	return n=={n} and buf.as_slice().eq_at(0,{lit(expected)})
'''
