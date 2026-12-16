"""Select the fixed K replay cases that reach a given implementation."""
from pathlib import Path
import re


def focused(source, tests, target):
    # Keep helpers, but execute only cases with a call path into this file.
    head = re.compile(r'^(?:pub )?fn (\w+)\(', re.M)
    wanted = set(head.findall(Path(target).read_text()))
    bodies = re.split(r'(?=^(?:pub )?fn \w+\()', tests, flags=re.M)
    calls = {m[1]: set(re.findall(r'\b(\w+)\(', body)) for body in bodies
             for m in [head.match(body)] if m}
    while True:
        reached = {name for name, refs in calls.items() if refs & wanted}
        if reached <= wanted:
            break
        wanted.update(reached)
    # Keep every declaration in the target, plus the functions its
    # fixtures call. Preserve all non-function declarations and exports
    # attached to retained functions. The full fallback uses the whole tree.
    sections = re.split(r'(?=^(?:@export_abi|(?:pub )?(?:record|fn) |const |sum ))',
                        source + tests, flags=re.M)
    functions = {m[1]: part for part in sections for m in [head.match(part)] if m}
    while True:
        refs = {call for name in wanted for call in re.findall(r'\b(\w+)\(',functions[name])}
        needed = refs & functions.keys()
        if needed <= wanted:
            break
        wanted.update(needed)
    selected = []
    for i,part in enumerate(sections):
        decl = head.match(sections[i+1] if part.startswith('@export_abi') else part)
        if not decl or decl[1] in wanted:
            selected.append(part)
    count = len([name for name in wanted if name.startswith('test_')])
    assert count, target
    print('Fixed replay', target, count, flush=True)
    return ''.join(selected)


def owner():
    # The private projection is portable. The methods below AimHeld
    # require the generated native binding and run only on fallback.
    projection = Path('owner.lsrk').read_text().split('record AimHeld:')[0]
    return '\n'.join([Path('types.lsrk').read_text(), Path('storage.lsrk').read_text(),
                      projection, Path('oracle/pair_cases.lsrk').read_text()])
