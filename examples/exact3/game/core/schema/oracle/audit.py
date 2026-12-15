"""Run the transitive test set for one implementation in a kmutate copy."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from replay import generate

def scan(text):
    seen = set()
    for name in re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_]\w*)', text, re.M):
        if name in seen:
            raise ValueError(f'duplicate declaration {name}')
        seen.add(name)
    sizes = {}
    for body in re.split(r'(?m)^(?:pub )?fn ', text)[1:]:
        sizes[body.split('(')[0]] = sum(int(bits)//8*int(n) for bits, n in re.findall(
            r'FixedArray\[[iuf](\d+), *(\d+)\]',body))
    largest = max(sizes, key=sizes.get)
    assert sizes[largest] < 65536, (largest,sizes[largest])
    return dict(names=len(seen), largest_local_arrays=sizes[largest], function=largest)


def join(core, root):
    def manifest(folder, path):
        return [(folder/name).read_text().rstrip()+'\n' for name in (folder/path).read_text().splitlines()
                if name and not name.startswith('#')]
    base = ''.join(manifest(core,'base/join'))
    delivery = core/'delivery'
    if 'record GDReader:' not in base:
        base += ''.join((delivery/p).read_text()+'\n' for p in (delivery/'join').read_text().splitlines()
                        if p in ('reader.lsrk','vendor/game/data/codec.lsrk','vendor/game/data/shape.lsrk'))
    return base+''.join(manifest(root,'join'))


def fixtures(root):
    vendor = root/'vendor/game/data'
    private = 'record GDSeq:'+ (vendor/'types.lsrk').read_text().split('record GDSeq:')[1].split('record GDHint:')[0]
    private += ''.join((vendor/(name+'.lsrk')).read_text()+'\n' for name in ['wire','fixed','slots','view'])
    # Use content's own encoder and digest in the private declaration replay.
    content = Path(os.environ.get('SCHEMA_CORE',root.parent))/'content'
    raw = (content/'content.lsrk').read_text()
    private += raw[raw.index('pub fn gc_content_hash('):raw.index('const GC_CONTENT_LIMIT')]
    raw = (content/'authoring.lsrk').read_text()
    private += raw[raw.index('pub fn gc_authoring_description_digest('):]
    return private + (root/'oracle/private.lsrk').read_text()


def focus(text, subject):
    # All assertions that call a function defined in the selected file,
    # including via private helpers. Keep transitive dependencies too.
    definition = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)\([^\n]*\n(?:[ \t][^\n]*\n|\n)*')
    called = {m[1]:set(re.findall(r'\b(\w+)\(',m[0])) for m in definition.finditer(text)}
    affected = set(m[1] for m in definition.finditer(subject))
    while True:
        prev = len(affected)
        affected.update(name for name, calls in called.items() if calls & affected)
        if len(affected)==prev:
            break
    tests = {t for t in affected if t.startswith('test_gc_')}
    assert tests
    needed = tests.copy()
    while True:
        prev = len(needed)
        for name in list(needed):
            needed.update(called.get(name, set()))
        if len(needed)==prev:
            break
    return definition.sub(lambda m: m[0] if m[1] in needed else '',text),len(tests)


if __name__ == '__main__':
    root = Path.cwd()
    core = Path(os.environ.get('SCHEMA_CORE',root.parent))
    vectors = (root/'oracle/vectors.txt').read_text()
    text = join(core,root)+fixtures(root)+'\n'.join(generate(vectors))
    print(scan(text), flush=True)
    text, count = focus(text,(root/sys.argv[1]).read_text())
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as temp:
        Path(temp,'audit.lsrk').write_text(text)
        result = subprocess.run([os.environ['LASER'],'test','audit.lsrk','--target=native64'],
                                cwd=temp,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        print(result.stdout)
        if result.returncode or f'{count}/{count} passed' not in result.stdout:
            sys.exit(1)
