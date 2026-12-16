"""Select fixed K tests reaching an edited module for kmutate --fast."""
import re

DECL = re.compile(r'^(?:pub )?(?:fn|const|record|sum) (\w+)', re.M)
TEST = re.compile(r'(?=^pub fn test_lc_)', re.M)


def select(path, code, tests):
    # Treat every reference as a potential call. A false positive costs an
    # extra fixed vector. The fallback still checks the entire translation unit.
    affected = set(DECL.findall(path.read_text()))
    all_code = code+'\n'+tests
    decls = list(DECL.finditer(all_code))
    callers = {}
    for i, start in enumerate(decls):
        end = decls[i+1].start() if i+1<len(decls) else len(all_code)
        for word in set(re.findall(r'\b\w+\b', all_code[start.end():end])):
            callers.setdefault(word, set()).add(start[1])
    queue = list(affected)
    while queue:
        for parent in callers.get(queue.pop(), ()):
            if parent not in affected:
                queue.append(parent)
                affected.add(parent)
    # Keep all helpers, including helpers declared after a test.
    parts = []
    for block in TEST.split(tests):
        if block.startswith('pub fn test_lc_') and DECL.match(block)[1] not in affected:
            block = re.sub(r'\Apub fn test_lc_[^\n]*\n(?:[ \t][^\n]*\n|\n)*', '', block+'\n')
        parts.append(block)
    selected = ''.join(parts)
    assert 'pub fn test_lc_' in selected, f'No direct vector for {path}'
    return selected
