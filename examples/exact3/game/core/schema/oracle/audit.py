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
    for name in ('payload','registration','rebuild','argwire','capability','boundary','capwire','kind','versions','detached','records','shapes','values','fetch','effective','loan','slot','page_layout','columnkind','resourcewire','resourceinfo','factory','gdr_fields','gdr_codec','gdr_construct','gdr_core','rowread','markcache','gameterms'):
        base += shared.internal((core/'shared'/(name+'.lsrk')).resolve())
    page = runpy.run_path(str(core/'oracle/base/pagehash_provider.py'))['source'](core)
    # Base already includes the current Game Data hash primitives. Keep
    # World's public plan entry exported for the integrated resource path.
    page = page[page.index('// The caller lends zeroed storage'):].replace('pub fn ', 'fn ').replace('pub record ', 'record ')
    plan = (core/'world/hash_plan.lsrk').read_text()
    assert page.endswith(plan.replace('@export_abi\n','').replace('pub fn ','fn '))
    page = page[:page.index('// Opaque registered resources.')]
    for entry in ('gc_pages_create', 'gc_pages_write', 'gc_pages_drop'):
        marker='fn '+entry+'('
        assert '@export_abi\npub '+marker in (core/'pages/map.lsrk').read_text()
        page=page.replace(marker,'@export_abi\npub '+marker)
    base += page+plan
    base += shared.internal((core/'shared/pagehash.lsrk').resolve())
    capture = runpy.run_path(str(core/'oracle/base/capture_provider.py'))['source'](core)
    base += capture.split('\n',1)[1].replace('pub record ', 'record ').replace('pub fn ', 'fn ')
    base += shared.internal((core/'shared/capture.lsrk').resolve())
    reads = runpy.run_path(str(core/'oracle/base/recording_provider.py'))['source'](core)
    base += reads[reads.index('pub fn gc_read_before('):].replace('pub record ', 'record ').replace('pub fn ', 'fn ')
    base += shared.internal((core/'shared/recording.lsrk').resolve())
    parser = runpy.run_path(str(core/'oracle/base/save_provider.py'))['source'](core)
    base += parser[parser.index('// Fixed prefix only.'):].replace('pub record ', 'record ').replace('pub fn ', 'fn ')
    base += shared.internal((core/'shared/parsed.lsrk').resolve())
    return base+''.join(manifest(root,'join'))


def newest(core):
    snapshots = core.parents[1]/'base/snapshot'
    return max((p for p in snapshots.iterdir() if p.is_dir() and p.name.isdigit()),
               key=lambda p:int(p.name))


def check_base(root):
    # The private files are Game Data and Content. Compare all of them
    # by bytes, even when their paths have no relation to a Base name.
    base = newest(root.parent)
    inventory = {p.relative_to(base):p.read_bytes() for p in base.rglob('*') if p.is_file()}
    matches = {}
    vendor = root.parent/'vendor/base'
    for name in ('number.lsrk','text.lsrk','fields.lsrk'):
        if (vendor/name).read_bytes() != inventory[Path(name)]:
            raise ValueError(f'core/vendor/base/{name} differs from newest Base {base.name}')
        print(f'core/vendor/base/{name} matches Base {base.name}',flush=True)
    private = root/'oracle/vendor'
    inputs = {path for _,path in (line.split() for line in (private/'sha256.txt').read_text().splitlines())}
    assert inputs == {p.relative_to(private).as_posix() for p in private.rglob('*')
                      if p.suffix in ('.rs','.lsrk')}
    for name in sorted(inputs):
        content = (private/name).read_bytes()
        same = [str(path) for path,b in inventory.items() if b==content]
        matches[name] = sorted(same)
    print(f'Compared {len(matches)} private inputs with {len(inventory)} Base {base.name} files, '
          f'{sum(bool(v) for v in matches.values())} identical',flush=True)
    return dict(snapshot=base.name,files=len(inventory),private_matches=matches)


def fixtures(root):
    core = Path(os.environ.get('SCHEMA_CORE',root.parent))
    pinned = root/'oracle/vendor'
    for entry in (pinned/'sha256.txt').read_text().splitlines():
        expected, path = entry.split()
        if sha256((pinned/path).read_bytes()).hexdigest() != expected:
            raise ValueError(f'changed private replay input {path}')
    vendor = pinned/'game/data'
    base = newest(core)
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
    history = runpy.run_path(str(core/'history/oracle/wire.py'))
    history['verify']()
    projection = runpy.run_path(str(core/'oracle/base/wire_provider.py'))['source'](core, False)
    assert projection in prelude and wire[describe:].strip() in prelude
    private += wire[:begin] + wire[add:describe]
    private += ''.join((vendor/(name+'.lsrk')).read_text()+'\n' for name in ['fixed','slots','escape','view'])
    private += (pinned/'description.lsrk').read_text()
    return private + ''.join((root/'oracle'/name).read_text() for name in
                             ('private.lsrk','resource_test.lsrk','closed_test.lsrk','scalar_test.lsrk','makers_test.lsrk','declared_test.lsrk','windows_test.lsrk','paged_test.lsrk','retained_test.lsrk','catalog_test.lsrk','observations_test.lsrk','sections_test.lsrk','captured_test.lsrk'))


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
