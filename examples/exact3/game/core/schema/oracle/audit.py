"""Run the transitive test set for one implementation in a kmutate copy."""
from hashlib import sha256
import importlib.util
import os
from pathlib import Path
import re
import runpy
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
    spec = importlib.util.spec_from_file_location('core_shared', core/'oracle/shared.py')
    shared = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(shared)
    base += runpy.run_path(str(core/'oracle/base/wire_provider.py'))['source'](core, False)
    for name in ('payload','registration','rebuild','argwire'):
        base += shared.internal((core/'shared'/(name+'.lsrk')).resolve())
    return base+''.join(manifest(root,'join'))


def fixtures(root):
    core = Path(os.environ.get('SCHEMA_CORE',root.parent))
    pinned = root/'oracle/vendor'
    for entry in (pinned/'sha256.txt').read_text().splitlines():
        expected, path = entry.split()
        if sha256((pinned/path).read_bytes()).hexdigest() != expected:
            raise ValueError(f'changed private replay input {path}')
    vendor = pinned/'game/data'
    base = core.parents[1]/'base/snapshot/007'
    number = (base/'number.lsrk').read_text()
    text = (base/'text.lsrk').read_text()
    private = (base/'fields.lsrk').read_text().split('pub record BaseJsonStep:')[0]
    private += number[number.index('fn base_format_width('):number.index('fn base_exact(')]
    # The refreshed lead prelude supplies both exports. Older integrations
    # (including the audit checkout) still need them from the same snapshot.
    prelude = join(core,root)
    for source, name, end in [(number,'digits','fn base_upper('),(text,'scalar','\n\n')]:
        start = '@export_abi\npub fn base_'+name+'('
        if 'fn base_'+name+'(' not in prelude:
            private += source[source.index(start):].split(end,1)[0].rstrip()+'\n'
    private += number[number.index('fn base_upper('):number.index('fn base_render(')]
    private += 'record GDSeq:'+ (vendor/'types.lsrk').read_text().split('record GDSeq:')[1].split('record GDHint:')[0]
    # The production scalar provider already includes Game Data diagnostics.
    wire = (vendor/'wire.lsrk').read_text()
    begin = wire.index('fn gd_number(')
    add = wire.index('@export_abi\npub fn gd_wire_add(')
    describe = wire.index('@export_abi\npub fn gd_describe(')
    assert wire[begin:add] + wire[describe:] in prelude
    private += wire[:begin] + wire[add:describe]
    private += ''.join((vendor/(name+'.lsrk')).read_text()+'\n' for name in ['fixed','slots','escape','view'])
    private += (pinned/'description.lsrk').read_text()
    return private + ''.join((root/'oracle'/name).read_text() for name in
                             ('private.lsrk','resource_test.lsrk','closed_test.lsrk','scalar_test.lsrk'))


def focus(text, subject, entries=None):
    # All assertions that call a function defined in the selected file,
    # including via private helpers. Keep transitive dependencies too.
    definition = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)\([^\n]*\n(?:[ \t][^\n]*\n|\n)*')
    # A named callback passed to a shared helper is a dependency too.
    names = {m[1] for m in definition.finditer(text)}
    called = {m[1]:names.intersection(re.findall(r'\b\w+\b',m[0])) for m in definition.finditer(text)}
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
