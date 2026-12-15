"""Join a copied tree and replay the vectors and private tests for one module."""
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
from join import join
from replay import tests

def suite(name, test=None):
    if name == 'spec':
        from check import replay_spec
        return join(['vendor/base/text','vendor/base/radix','../types','spec']) + replay_spec()
    # Keep each declaration verbatim, including the mutated body. Follow
    # calls backwards to test roots and forwards to their dependencies.
    source = join(Path('modules').read_text().split()) + tests()
    decl = r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) +(\w+)'
    starts = list(re.finditer(decl, source))
    blocks = {m[1]: source[m.start():starts[i+1].start() if i+1<len(starts) else len(source)]
              for i,m in enumerate(starts)}
    assert len(blocks)==len(starts)
    deps = {key:set(re.findall(r'\b\w+\b',text)) & blocks.keys() for key,text in blocks.items()}
    affected = set(re.findall(decl,Path(name+'.lsrk').read_text()))
    while True:
        more = {key for key,calls in deps.items() if calls & affected} - affected
        if not more: break
        affected |= more
    used = {key for key in affected if key.startswith('test_ce_')}
    if test:
        target="test_ce_native_"+test
        assert target in used
        used={target}
    assert used
    while True:
        more = set.union(*(deps[key] for key in used)) - used
        if not more: break
        used |= more
    return ''.join(text for key,text in blocks.items() if key in used)

def run(name):
    with TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        path=Path(tmp)/('mut_'+name+'.lsrk')
        path.write_text(suite(name))
        return subprocess.call([os.environ['LASER'],'test',path])
if __name__=='__main__':
    sys.exit(run(sys.argv[1]))
