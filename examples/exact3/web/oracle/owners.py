"""Private dependencies and source order of landed group implementations."""
from pathlib import Path
import re


def order(group, default):
    names = {
        'chunks': 'chunk_api chunk_policy chunk_documents',
        'draw': 'bytes turn form layout writers signature difference',
        'images': 'imports bytes img_dims paths media',
    }
    if group not in names:
        return default
    paths = [Path(group, n+'.lsrk') for n in names[group].split()]
    return paths+sorted(set(default)-set(paths))


def inputs(groups, local):
    before = []
    if 'chunks' in groups:
        before.append(Path('chunks/vendor/base/codec.lsrk'))
    if 'edits' in groups:
        # The syntax reader calls the private base_read_decimal.
        before.extend(Path('edits/vendor/base', name+'.lsrk') for name in ('fields','radix','number'))
        root = Path('edits/vendor/syntax')
        before.append(root/'shared.lsrk')
        before.extend(root/'lex'/(name+'.lsrk') for name in
                      'grammar_table text lib lex_raw literals rows cook lexer'.split())
    if 'sanitize' in groups:
        root = Path('sanitize/vendor/contract')
        before.extend([root/'shared.lsrk',root/'url.lsrk'])
    return before+local


def record_helpers():
    # Match the records group's private dependency closure, leaving
    # the shared base definitions with the rest of the web graph.
    definitions = {}
    pattern = r'^(?:pub )?(?:fn|const|record|sum) +(\w+)'
    for path in sorted(Path('records/vendor').rglob('*.lsrk')):
        if 'base' in path.parts:
            continue
        src = re.sub(r'^(?:@export_abi|from .*?)\n','',path.read_text(),flags=re.M)
        starts = list(re.finditer(pattern,src,re.M))
        for i,m in enumerate(starts):
            assert m[1] not in definitions
            end = starts[i+1].start() if i+1<len(starts) else len(src)
            definitions[m[1]] = (path,src[m.start():end])
    def refs(s):
        return set(re.findall(r'\b\w+\b',s)) & definitions.keys()
    pending = refs('\n'.join(p.read_text() for p in Path('records').glob('*.lsrk')))
    used = set()
    while pending:
        n = pending.pop()
        used.add(n)
        pending |= refs(definitions[n][1])-used
    return [v for k,v in definitions.items() if k in used]
