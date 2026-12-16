"""Exercise the pre-compilation source gate against Rust-answer substitutions.

Restore the reference module including its original return expressions. At
the first non-const body, insert a call to one K target and discard the
Result. Keep every other named call in an inactive branch, in the same
order. Thus the call inventory alone cannot reject any of these candidates.
No negative candidate reaches the compiler or counts as runtime coverage.
"""
from pathlib import Path
import json, os, re
from witness import CALL, verify

s = Path(os.environ['S'])
package = Path.cwd().name
reference = Path(os.environ['RUST_TREE']) / 'game' / package
installed = s / 'overlay' / 'game' / package
bindings = (s / 'abi/port.rs').read_text()
arities = {name: len(args.split(',')) if args else 0
           for name, args in re.findall(r'^pub fn (\w+)\(([^)]*)\) -> Result<', bindings, re.M)}
manifest = json.loads(Path('oracle/adapter/entries.json').read_text())
refused = []
for relative, row in manifest.items():
    verify(relative, (installed / relative).read_text(), row)
    if not row['calls']:
        continue
    path = 'tests/common/script.rs' if relative == 'examples/support/script.rs' else relative
    stock = (reference / path).read_text()
    body = re.search(r'^ *(?:pub(?:\(crate\))? +)?fn +\w+[^;{]*\{', stock, re.M)
    assert body, relative
    for selected, target in enumerate(row['calls']):
        calls = []
        for i, name in enumerate(row['calls']):
            args = ','.join(['Default::default()'] * arities[name])
            statement = f'let _ = port_ffi::{name}({args});'
            calls.append(statement if i == selected else 'if false { '+statement+' }')
        candidate = stock[:body.end()]+'\n'+'\n'.join(calls)+'\n'+stock[body.end():]
        assert CALL.findall(candidate) == row['calls']
        try:
            verify(relative, candidate, row)
        except ValueError as error:
            assert 'installed body differs' in str(error)
            refused.append([relative, selected, target])
        else:
            raise AssertionError(f'{relative}: accepted Rust answer with {target} discarded')
assert len(refused) == sum(len(r['calls']) for r in manifest.values()) > 0
report = dict(targets=len({r[2] for r in refused}), refused=len(refused), cases=refused)
(s / 'substitutions.json').write_text(json.dumps(report, indent=2)+'\n')
print(f"{package}: rejected {len(refused)} Rust-answer candidates across {report['targets']} K targets before compilation")
