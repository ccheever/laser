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
    base += ''.join(manifest(core,'base/data.join'))
    return base+''.join(manifest(root,'join'))


def fixtures(root):
    vendor = Path(os.environ.get('SCHEMA_CORE',root.parent)).parent/'data'
    # Game data's view renderer uses scalar decoding and shortest decimal
    # formatting. Take these definitions straight from the published base.
    base = max(p for p in (vendor.parents[1]/'base/snapshot').iterdir() if p.name.isdigit())
    number = (base/'number.lsrk').read_text()
    text = (base/'text.lsrk').read_text()
    private = (base/'fields.lsrk').read_text().split('pub record BaseJsonStep:')[0]
    private += number[number.index('fn base_format_width('):number.index('fn base_exact(')]
    private += number[number.index('@export_abi\npub fn base_digits('):number.index('fn base_render(')]
    private += text[text.index('@export_abi\npub fn base_scalar('):].split('\n\n')[0]+'\n'
    private += 'record GDSeq:'+ (vendor/'types.lsrk').read_text().split('record GDSeq:')[1].split('record GDHint:')[0]
    private += ''.join((vendor/(name+'.lsrk')).read_text()+'\n' for name in ['wire','fixed','slots','escape','view'])
    # Use content's own encoder and digest in the private declaration replay.
    content = Path(os.environ.get('SCHEMA_CORE',root.parent))/'content'
    raw = (content/'content.lsrk').read_text()
    private += raw[raw.index('pub fn gc_content_hash('):raw.index('const GC_CONTENT_LIMIT')]
    raw = (content/'authoring.lsrk').read_text()
    private += raw[raw.index('pub fn gc_authoring_description_digest('):raw.index('record GcContentListingResult:')]
    return private + (root/'oracle/private.lsrk').read_text()


def focus(text, subject, entries=None):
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
    tests = entries or {t for t in affected if t.startswith('test_gc_')}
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
        from toolchain import linker
        linker(Path(temp))
        Path(temp,'audit.lsrk').write_text(text)
        result = subprocess.run([os.environ['LASER'],'test','audit.lsrk','--target=native64'],
                                cwd=temp,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        print(result.stdout)
        if result.returncode or f'{count}/{count} passed' not in result.stdout:
            sys.exit(1)
