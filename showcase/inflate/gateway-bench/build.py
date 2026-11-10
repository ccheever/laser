"""Build measurement programs only in the authorized private directory; no installs."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EXT = ROOT.parent / '_src/a0b'
BUILD = EXT / 'build'
ZNG = EXT / 'zlib-ng-425439062b114a0f6cf625022c41d929c7e879f9'
FFLATE = EXT / 'fflate-dcb3714a6c25db3a2748641019c5277413d09714'
HERMES = Path.home() / '.cargo/hermes-lean-sys/hermes-vanilla-d412d3bd8512-v5/bc71c7b398f1d41a5390761b75ce72e7be234aa48cb1ddec947224188ed6a4f2'

def run(args):
    print(' '.join(map(str, args)), flush=True)
    subprocess.run(list(map(str, args)), check=True, env={**os.environ, 'TMPDIR': str(BUILD)})

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def main():
    BUILD.mkdir(parents=True, exist_ok=True)
    lib = EXT / 'libdeflate-c8c56a20f8f621e6a966b716b31f1dedab6a41e3'
    if not lib.exists():
        shutil.copytree(ROOT.parent / '_src/a0' / lib.name, lib)
    run(['cmake', '-S', lib, '-B', BUILD / 'libdeflate', '-DCMAKE_BUILD_TYPE=RelWithDebInfo',
         '-DCMAKE_C_FLAGS_RELWITHDEBINFO=-O3 -g -mcpu=native -DNDEBUG', '-DLIBDEFLATE_BUILD_SHARED_LIB=OFF',
         '-DLIBDEFLATE_BUILD_GZIP=OFF', '-DLIBDEFLATE_BUILD_TESTS=OFF'])
    run(['cmake', '--build', BUILD / 'libdeflate', '-j6'])
    flags = ['cc', '-O3', '-g', '-mcpu=native', '-fno-lto']
    run(flags + ['-DZNG', '-I' + str(BUILD / 'zlib-ng'), HERE / 'native.c', BUILD / 'zlib-ng/libz-ng.a', '-o', BUILD / 'zlib-ng-bench'])
    run(flags + [HERE / 'native.c', '-lz', '-o', BUILD / 'system-zlib-bench'])
    run(flags + ['-DLIBDEFLATE', '-I' + str(lib), HERE / 'native.c', BUILD / 'libdeflate/libdeflate.a', '-o', BUILD / 'libdeflate-bench'])
    run(['c++', '-std=c++17', '-O3', '-g', '-I' + str(HERMES / 'include'), HERE / 'hermes-host.cpp',
         HERMES / 'lib/libhermesvmlean_a.a', HERMES / 'lib/libjsi.a', HERMES / 'lib/libboost_context.a', '-framework', 'Foundation', '-framework', 'CoreFoundation',
         '-licucore', '-o', BUILD / 'hermes-host'])
    entry = BUILD / 'fflate-entry.ts'
    package = EXT / 'fflate-package-0.8.3'
    if not package.exists():
        shutil.copytree(Path.home() / '.bun/install/cache/fflate@0.8.3@@@1', package)
    entry.write_text("import { Unzlib } from '" + str(package / 'esm/browser.js') + "'; globalThis.Unzlib = Unzlib;\n")
    run(['bun', 'build', entry, '--target=browser', '--format=iife', '--outfile=' + str(BUILD / 'fflate-bundle.js')])
    manifest = [json.loads(line) for line in (HERE / 'recorded/corpus.jsonl').read_text().splitlines()]
    for connection in sorted({r['connection'] for r in manifest}):
        rows = [r for r in manifest if r['connection'] == connection]
        (BUILD / (connection + '.tsv')).write_text(''.join(f"{r['wire']} {r['plain']} {r.get('diagnostic', '-')}\n" for r in rows))
        for schedule in ['app', 'whole']:
            config = {'schedule': schedule, 'messages': [{'wire': list((EXT / r['wire']).read_bytes()),
                        'plain': list((EXT / r['plain']).read_bytes())} for r in rows]}
            script = BUILD / (connection + '-' + schedule + '.js')
            script.write_text((BUILD / 'fflate-bundle.js').read_text() + '\nvar BENCH=' + json.dumps(config, separators=(',', ':')) + ';\n' + (HERE / 'fflate.js').read_text())
            run([HERMES / 'bin/hermesc', '-O', '-emit-binary', '-out', script.with_suffix('.hbc'), script])
    sources = ['apps/excord/discord/gateway.ts', 'apps/excord/discord/gateway.test.ts', 'apps/excord/live.ts',
               'apps/excord/fixture/server.ts', 'apps/excord/fixture/world.ts', 'apps/excord/fixture/transcript-world.ts']
    receipt = {'commands': 'build.py; zlib-ng cmake command in README.md',
      'zlib_ng_commit': '425439062b114a0f6cf625022c41d929c7e879f9',
      'fflate_commit': 'dcb3714a6c25db3a2748641019c5277413d09714',
      'libdeflate_commit': 'c8c56a20f8f621e6a966b716b31f1dedab6a41e3',
      'hermes_receipt': json.loads((HERMES / 'hermes-input-receipt.json').read_text()),
      'sha256': {str(p.relative_to(EXT)): sha(p) for p in [BUILD / 'zlib-ng-bench', BUILD / 'system-zlib-bench',
          BUILD / 'libdeflate-bench', BUILD / 'hermes-host', BUILD / 'fflate-bundle.js', FFLATE / 'src/index.ts', package / 'esm/browser.js']},
      'product_sources_sha256': {p: sha(EXT / 'exact2' / p) for p in sources},
      'compiler': subprocess.check_output(['cc', '--version'], text=True),
      'node': subprocess.check_output(['node', '--version'], text=True).strip(),
      'bun': subprocess.check_output(['bun', '--version'], text=True).strip()}
    # Header receipt is long; keep only runtime provenance, retaining the complete original privately.
    receipt['hermes_receipt'] = {k: v for k, v in receipt['hermes_receipt'].items() if k != 'headers'}
    (HERE / 'recorded/build.json').write_text(json.dumps(receipt, indent=2) + '\n')

if __name__ == '__main__':
    main()
