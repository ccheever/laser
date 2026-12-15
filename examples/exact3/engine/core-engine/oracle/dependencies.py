"""Project vendored declarations with the same cuts as the group oracles."""
from pathlib import Path
import sys

root = Path.cwd()
sys.path.insert(0, str(root / 'oracle'))
if root.name == 'fields':
    import join
    print(join.select(join.schema+'enums', 'sc_image_edges'))
    math = join.join('vendor/base/libm/integral')
    support = Path('../state/support/prerequisites.lsrk')
    if support.exists():
        for name in ('fn base_m_integral(', 'pub fn base_ceilf('):
            start = math.index(name)
            end = math.index('\n\n', start)
            assert math[start:end] in support.read_text()
            if name.startswith('pub '):
                start -= len('@export_abi\n')
                assert math.startswith('@export_abi\n', start)
            math = math[:start] + math[end:]
    print(math)
    print(join.join('vendor/engine/stdlib/records'))
    print(join.join('vendor/engine/stdlib/time').split('@export_abi\nfn stdlib_calendar_diff')[0])
    print(join.scene)
    print(join.md)
elif root.name == 'snapshot':
    from deps import dep
    vp = dep('viewport')
    prefix = vp[:vp.index('// Common currency')]
    assert dep('helpers').startswith(prefix)
    code = dep('code')
    for line in code.splitlines():
        if line.startswith(('const CE_BAD:', 'const CE_SPACE:')):
            assert line in Path('../state/support/prerequisites.lsrk').read_text().splitlines()
            code = code.replace(line + '\n', '')
    body = dep('helpers')[len(prefix):] + vp[len(prefix):] + code
    print(body.replace('@export_abi\n', '').replace('pub fn ', 'fn '))
else:
    raise ValueError(root)
