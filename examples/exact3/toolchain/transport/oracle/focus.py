"""Small Wasm replays use the very same functions and vector assertions as the full run."""
import re

families = {
    'pem': ['pem'], 'archives': ['archives'], 'route': ['route','ca','name','bad_name','request'],
    'wire': ['label','origin','timeout','name','signature','request','message'],
    'protocol': ['response'], 'read': ['read','parent','changed'], 'head': ['head'],
    'record': ['record'], 'deadline': ['deadline'], 'stage': ['stage'], 'errors': ['error'],
    'bundle': ['bundle'], 'roots': ['roots'], 'settings': ['pin','epoch','observe'],
    'request': ['attempt'],
}


def reachable(code, work):
    """Keep top-level functions transitively referenced by the selected tests."""
    start = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)\(')
    entries = list(start.finditer(code))
    functions = {e[1]: code[e.start():entries[i+1].start() if i+1 < len(entries) else None]
                 for i,e in enumerate(entries)}
    assert len(entries) == len(functions)
    names = set()
    todo = ['xtc_transport_tests']
    while todo:
        name = todo.pop()
        if name in names:
            continue
        names.add(name)
        todo.extend(set(re.findall(r'\b\w+\b', functions[name])) & functions.keys() - names)
    body = '\n'.join(s for key,s in functions.items() if key in names)
    used = set(re.findall(r'\b\w+\b', body))
    # Inferred local variables can also require an imported record.
    for line in code[:entries[0].start()].splitlines():
        if line.startswith('from '):
            module = work / line.split('"')[1]
            for signature in module.read_text().splitlines():
                match = re.match(r'pub fn (\w+)\(', signature)
                if match and match[1] in used:
                    used.update(re.findall(r'\bXtc\w+', signature))
    imports = []
    for line in code[:entries[0].start()].splitlines():
        if line.startswith('from ') and used.intersection(line.split(' import ')[1].split(', ')):
            module, members = line.split(' import ')
            imports.append(module+' import '+', '.join(x for x in members.split(', ') if x in used))
    return '\n'.join([*imports,body])
