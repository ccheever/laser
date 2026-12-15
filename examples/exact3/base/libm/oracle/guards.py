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
        tags = {'u32':('0x12345678','0x65432109'), 'u64':('0x12345678','0x65432109'),
                'f32':('314.0','271.0'), 'f64':('314.0','271.0')}[ty]
        line_text = code[i].lstrip('\t')
        indent = code[i][:len(code[i])-len(line_text)]
        if line_text.startswith('if '):
            expr = re.match(r'if (.*?):(?= (?:return |\w+=)|$)', line_text)[1]
        else:
            # A named Boolean chooses the direct or reduced logarithm.
            expr = re.match(r'(?:let )?\w+=(.+)', line_text)[1]
        end = i+1
        while end < len(code) and code[end].startswith('\t'):
            end += 1
        # Keep code after the probe so enclosing loops and conditionals
        # still have their original scope and return paths.
        body = [signature, *code[j+1:i], f'{indent}if {expr}: return {tags[0]}',
                f'{indent}if not ({expr}): return {tags[1]}', *code[i:end]]
        out.append('\n'.join(body))
        out.append('@export_abi\npub fn test_'+name+'() -> bool:')
        for cases, tag in zip((yes, no),tags):
            for args in cases.split(';'):
                out.append(f'\tif {name}({args})!={tag}: return false')
        out.append('\treturn true')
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
