"""Compare the K owners with unmodified functions from the pinned Rust sources."""
import json, os, shutil, subprocess, sys
from pathlib import Path
from test_reports import checked

def together(root, folder):
    # Compile all public modules as siblings. Coalesce only the import
    # lists of the test clients. Never concatenate implementation sources.
    types, imports, bodies = set(), [], []
    for path in sorted((root/'shared').glob('*.lsrk')):
        shutil.copyfile(path, folder/path.name)
        for line in (root/'shared/tests'/path.name).read_text().splitlines():
            if line.startswith('from "types.lsrk" import '):
                types.update(line.split(' import ')[1].split(', '))
            elif line.startswith('from '):
                imports.append(line)
            else:
                bodies.append(line)
    code = ['from "types.lsrk" import '+', '.join(sorted(types)), *imports, *bodies]
    (folder/'all.lsrk').write_text('\n'.join(code)+'\n')
    env = dict(os.environ)
    if sys.platform == 'darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    laser = os.environ['LASER']
    result = checked(subprocess.check_output([laser,'test','all.lsrk','--json','--native-timeout-ms','3600000'],env=env,cwd=folder), ['all.lsrk'])
    assert result['ok'] and result['passed']==sum(s.startswith('pub fn test_apple_') for s in bodies)>0
    subprocess.run([laser,'build','all.lsrk','--target=wasm32','--release','--lean','-o','all.wasm'],
                   cwd=folder, check=True)
    n = int(subprocess.check_output(['node',root/'oracle/wasm.js','all.wasm'],cwd=folder))
    assert n==result['passed']
    return dict(imports=len(imports), frozen_types=len(types), native=result['passed'], wasm=n)

def check(root, folder):
    folder.mkdir(parents=True, exist_ok=True)
    rust = Path(os.environ['RUST_TREE'])
    lib = (rust/'apple/src/lib.rs').read_text()
    win = (rust/'apple/src/window.rs').read_text()
    api = (rust/'engine/api/src/lib.rs').read_text()
    def part(source, begin, end):
        start = source.index(begin)
        return source[start:source.index(end, start)]
    original = [
        part(lib, 'enum TurnRetention {', 'impl TurnRetention'),
        'struct Turns { turns: TurnRetention }\nimpl Turns {',
        part(lib, '    pub fn keep_turns(', '    pub fn record('), '}',
        part(win, 'pub(crate) struct WakeBox {', '#[doc(hidden)]'),
        part(api, 'pub enum WindowIntent {', '\n#[derive('),
        part(win, 'pub unsafe fn write_window_intent_out(', '#[doc(hidden)]')]
    (folder/'original.rs').write_text('\n'.join(original))
    for path in ['types.lsrk','shared/sessions.lsrk','shared/windows.lsrk','shared/wakes.lsrk',
                 'shared/hooks.lsrk','oracle/storage.lsrk','oracle/storage.rs']:
        shutil.copyfile(root/path, folder/Path(path).name)
    subprocess.run([os.environ['LASER'],'build','storage.lsrk','--release','--lean',
                    '--emit-abi','abi','--static-lib','./libstorage.a'],cwd=folder,check=True)
    subprocess.run(['rustc','--edition=2021','--cfg','exact_core_product','storage.rs',
                    '-Lnative=.','-lstatic=storage','-o','compare'],cwd=folder,check=True)
    counts = subprocess.check_output(['./compare'], cwd=folder, text=True).split()
    assert counts == ['6561','25','132']
    record = dict(zip(('turn_traces','window_intents','wake_lifetimes'),map(int,counts)))
    record['joined_clients'] = together(root, folder)
    return record

if __name__ == '__main__':
    print(check(Path.cwd(), Path(os.environ['CARGO_TARGET_DIR'])/'apple-shared'/'storage'))
