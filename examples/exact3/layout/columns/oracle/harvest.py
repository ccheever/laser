"""Compile the observer separately from the unmodified integration binaries."""
from pathlib import Path
import hashlib
import json
import lzma
import os
import shutil
import struct


def libraries(run, work, release):
    flags = ['--release'] if release else []
    log = run(2, 'cargo', 'build', '--offline', '--locked', *flags, '-p',
              'exact-layout-columns', '--message-format=json', cwd=work)
    libs = {}
    for line in log.splitlines():
        if line.startswith('{'):
            event = json.loads(line)
            if event['reason'] == 'compiler-artifact':
                for f in event['filenames']:
                    if f.endswith('.rlib'):
                        libs[event['target']['name']] = Path(f)
    opts = ['--edition=2024']
    if release:
        opts += ['-Copt-level=3', '-Cpanic=abort']
    opts += sorted({'-Ldependency='+str(p.parent) for p in libs.values()})
    for name in ['exact_layout', 'exact_layout_columns', 'exact_layout_block']:
        opts += ['--extern', name+'='+str(libs[name])]
    return opts


def harvest(run, s, work, label):
    directory = s/label
    if directory.exists():
        shutil.rmtree(directory)
    directory.mkdir()
    opts = libraries(run, work, False)
    tests = 0
    for test in sorted((work/'layout/columns/tests').glob('*.rs')):
        path = s/('observe_'+test.name)
        source = test.read_text().replace('exact_layout_columns::', 'watched::')
        if test.stem == 'hostile':
            source += '\n'+Path('oracle/cases.rs').read_text()
        path.write_text(source+f'\n#[path="{Path("oracle/watch.rs").resolve()}"] mod watched;\n')
        run(2, 'rustc', '--test', *opts, path, '-o', s/'observe', cwd=work)
        result = run(2, s/'observe', '--include-ignored', '--test-threads=1',
                     env=dict(os.environ, LC_VECTORS=str(directory)))
        tests += result.count(' ... ok')
    frames = 0
    count = 0
    digest = hashlib.sha256()
    out = s/(label+'.xz')
    with lzma.open(out, 'wb', preset=1) as stream:
        for path in sorted(directory.iterdir()):
            data = path.read_bytes()
            raw = path.name.encode()+b'\0'+struct.pack('<Q', len(data))+data
            stream.write(raw)
            digest.update(raw)
            p = 0
            while p < len(data):
                end = p+4+4*struct.unpack_from('<I', data, p)[0]
                p += 4
                while p < end:
                    tag, n = struct.unpack_from('<II', data, p)
                    if tag == 11:
                        count += 1
                    p += 8+n*4
                assert p == end
                frames += 1
    print(label, tests, frames, count, digest.hexdigest())
    return dict(cases=tests, frames=frames, steps=count, sha256=digest.hexdigest())
