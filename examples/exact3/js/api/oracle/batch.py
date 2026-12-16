"""Compile one isolated call graph per mutation while sharing unchanged definitions."""
import re

# K in these joined programs has top-level declarations and line comments.
# Preserve bytes inside literals and comments when renaming a definition.
token = re.compile(r'//[^\n]*|(?:b)?"(?:\\.|[^"\\])*"|\b[A-Za-z_]\w*\b')
decl = re.compile(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)', re.M)

def definitions(source):
    matches = list(decl.finditer(source))
    parts = {}
    for i, match in enumerate(matches):
        name = match[1]
        assert name not in parts, name
        end = matches[i+1].start() if i+1 < len(matches) else len(source)
        parts[name] = source[match.start():end]
    return parts

def clones(source, rows, witnesses=None):
    """Clone only definitions between the changed line and the selected entry."""
    parts = definitions(source)
    uses = {n:set(token.findall(text)) & parts.keys() for n,text in parts.items()}
    added = []
    labels = []
    for i, row in enumerate(rows):
        old, new = row.split('\t')
        new = new.replace(r'\n','\n').replace(r'\t','\t')
        target = next(n for n, text in parts.items() if old in text)
        assert source.index(old) == source.index(parts[target]) + parts[target].index(old)
        reachable = {target}
        while True:
            parents = {n for n, refs in uses.items() if refs & reachable}
            if parents <= reachable:
                break
            reachable |= parents
        prefix = f'edit{i}_'
        if witnesses is not None:
            witness = witnesses[i]
            assert witness.startswith('test_') and witness in reachable, (row, witness)
            roots = {witness}
            labels.append('test_' + prefix + witness[5:])
        else:
            roots = {n for n in reachable if parts[n].startswith('@export_abi')}
            assert roots, row
            labels.append(prefix)
        needed = set(roots)
        while True:
            children = set().union(*(uses[n] for n in needed)) & reachable
            if children <= needed:
                break
            needed |= children
        assert target in needed
        rename = {n: prefix + n for n in needed}
        if witnesses is not None:
            rename[witness] = labels[-1]
        for n, text in parts.items():
            if n not in needed:
                continue
            if n == target:
                text = text.replace(old, new, 1)
            added.append(token.sub(lambda m: rename.get(m[0], m[0]), text))
    return source + '\n' + '\n'.join(added), labels
