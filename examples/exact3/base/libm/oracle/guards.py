"""Probe decisions that can round to the same public word on both paths.

For a real call, run a private copy of the K function up to the guard.
Replace the two continuations with distinct tags, preserving the prefix
and predicate from the source under test. An early return gets neither
tag, so it cannot count as a hit. No probe runs in the library build.
"""
from pathlib import Path
import re


def tests():
    from replay import WORD
    out = [WORD]
    lines = Path('oracle/guards.tsv').read_text().splitlines()
    for row in lines:
        if not row or row.startswith('#'):
            continue
        module, line, yes, no = row.split('\t')
        i = int(line)-1
        code = Path(module+'.lsrk').read_text().splitlines()
        j = next(j for j in range(i, -1, -1) if re.match(r'(pub )?fn ', code[j]))
        signature = code[j].removeprefix('pub ')
        name = f'probe_{module}_{line}'
        signature = re.sub(r'^fn \w+', 'fn '+name, signature)
        ty = signature.split(' -> ')[1].strip(':')
        record = {
            'BaseMathSplit': ('hi', 'hi: {},lo: 0.0'),
            'BaseMathFSplit': ('hi', 'hi: {},lo: 0.0'),
            'BaseMathReduced': ('r', 'r: {},tail: 0.0,quadrant: 0'),
            'BaseMathTriple': ('x', 'x: {},y: 0.0,z: 0.0'),
        }.get(ty)
        tags = ('314.0','271.0') if record or ty in ('f32','f64') else (
            ('314','271') if ty=='i32' else ('0x12345678','0x65432109'))
        line_text = code[i].lstrip('\t')
        indent = code[i][:len(code[i])-len(line_text)]
        chained = line_text.startswith('else if ')
        line_text = line_text.removeprefix('else ')
        if line_text.startswith('if '):
            expr = re.match(r'if (.*?):(?= (?:return |\w+=)|$)', line_text)[1]
        else:
            # A named Boolean chooses the direct or reduced logarithm.
            expr = re.match(r'(?:let )?\w+=(.+)', line_text)[1]
        if module=='power' and i+1==125:
            # The mutator reports two different > operators identically.
            # Probe the compensated threshold directly at a low-part tie
            # as well as exercising the full function with real inputs.
            out.append(f"""fn probe_overflow(z,ph,pl: f64) -> bool:
	return {expr}

@export_abi
pub fn test_probe_overflow() -> bool:
	let edge=0.00000000000000008008566259537294
	if probe_overflow(z: 1024.0,ph: 1024.0,pl: -edge): return false
	return probe_overflow(z: 1024.0,ph: 1024.0,pl: 0.0)""")
        end = i+1
        while end < len(code) and code[end].startswith('\t'):
            end += 1
        # Keep code after the probe so enclosing loops and conditionals
        # still have their original scope and return paths.
        result = tags
        if record:
            result = [f'{ty}({record[1].format(v)})' for v in tags]
        body = [signature, *code[j+1:i], f'{indent}if {expr}: return {result[0]}',
                f'{indent}if not ({expr}): return {result[1]}', *code[i:end]]
        if chained:
            resume = i+1
            while resume < end and code[resume].startswith(indent+'\t'):
                resume += 1
            body = [signature,*code[j+1:i],f'{indent}else if {expr}: return {result[0]}',
                    f'{indent}else: return {result[1]}',*code[resume:end]]
        out.append('\n'.join(body))
        out.append('@export_abi\npub fn test_'+name+'() -> bool:')
        for cases, tag in zip((yes, no),tags):
            for args in cases.split(';'):
                value = f'{name}({args})'
                if record:
                    out.append(f'\tlet result_{len(out)}={value}')
                    value = f'result_{len(out)-1}.{record[0]}'
                out.append(f'\tif {value}!={tag}: return false')
        out.append('\treturn true')
    # Expose the actual intermediate words from the K under test.
    # A one-bit change here may vanish in the final rounding.
    for module, func, before, probe, value in [
        ('power', 'base_m_exp_poly', 'let t=x*x', 'probe_exp_p5', 'e'),
        ('single', 'base_m_f_log', 'var ix=', 'probe_log_lg4', 'log_lg4'),
        ('cube', 'base_cbrtf', 'var t=', 'probe_cbrtf_start', 'h'),
    ]:
        code = Path(module+'.lsrk').read_text().split('fn '+func+'(',1)[1]
        prefix, sep, _ = code.partition('\n\t'+before)
        assert sep and '\nfn ' not in prefix
        out.append(f'fn {probe}({prefix}\n\treturn {value}')
    out.append(Path('oracle/private.lsrk').read_text())
    return '\n'.join(out)+'\n'


def verify(source, run, work, laser):
    probes = tests()
    count = probes.count('pub fn test_probe_')
    path = work/'guards.lsrk'
    path.write_text(source+'\n'+probes)
    output = run(laser,'test',path)
    assert count and f'{count}/{count} passed' in output,output[-500:]
    run(laser,'build',path,'--target=wasm32','--release','--lean','-o',work/'guards.wasm')
    run('node','oracle/wasm.js',work/'guards.wasm',str(count),'laser_test_probe_')
    return dict(tests=count, wasm=True)
