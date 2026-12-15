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
    # A fields subset may omit state even when its files are installed.
    if '--state-math' in sys.argv[1:]:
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
else:
    raise ValueError(root)
