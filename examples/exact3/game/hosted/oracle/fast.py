"""Select K tests by transitive declaration use, including the committed vectors."""
import os
import re
import sys
import tempfile
import subprocess
from pathlib import Path
from join import join
from replay import probes, replay


def pieces(source):
    pattern = r'^(?:pub )?(?:fn|const|record|sum) (\w+)[^\n]*(?:\n\t[^\n]*)*'
    return {m[1]: m[0] for m in re.finditer(pattern, source, re.M)}


def select(code, wanted):
    decls = pieces(code)
    references = {k: set(re.findall(r'\b\w+\b', v)) & decls.keys() for k, v in decls.items()}

    def closure(name):
        seen = set()
        pending = {name}
        while pending:
            name = pending.pop()
            seen.add(name)
            pending.update(references[name] - seen)
        return seen

    names = set()
    for name in decls:
        if name.startswith('test_hw_'):
            deps = closure(name)
            if deps & wanted:
                names.update(deps)
    # An uncovered mutation must survive. Never fail on an empty selection.
    if not names:
        return code
    return '\n\n'.join(d for k, d in decls.items() if k in names) + '\n'


def suite():
    text = join() + '\n' + replay(Path('oracle/vectors.txt').read_text())
    for name in ('answers', 'plain'):
        text += probes(Path('oracle/' + name + '.txt').read_text())
    return text + '\n' + '\n'.join(p.read_text() for p in sorted(Path('oracle').glob('*.lsrk')))


if __name__ == '__main__':
    focus = Path(sys.argv[1])
    current = pieces(focus.read_text())
    original = os.environ.get('HW_SOURCE')
    before = pieces((Path(original)/focus).read_text()) if original else {}
    changed = {k for k, v in current.items() if before.get(k) != v}
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
        f = Path(d)/'focused.lsrk'
        f.write_text(select(suite(), changed or set(current)))
        sys.exit(subprocess.call([os.environ['LASER'], 'test', f]))
