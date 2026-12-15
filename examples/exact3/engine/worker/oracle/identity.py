"""Identify the selected executable separately from the checkout revision."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def base():
    vendor=Path('vendor/api/vendor/base')
    files={str(p.relative_to(vendor)):p for p in vendor.rglob('*.lsrk')}
    manifest=json.loads(Path('oracle/base.json').read_text())
    version=(vendor/'SNAPSHOT').read_text().strip()
    assert version==manifest['snapshot'] and files.keys()==manifest['sha256'].keys()
    root=Path(os.environ.get('BASE_SNAPSHOTS','../../base/snapshot'))
    snapshots=sorted(root.glob('[0-9][0-9][0-9]'))
    if snapshots:
        assert snapshots[-1].name==version, 'refresh vendor/api/vendor/base to '+snapshots[-1].name
    for name, path in sorted(files.items()):
        matches=[s.name for s in snapshots if (s/name).is_file() and (s/name).read_bytes()==path.read_bytes()]
        if snapshots:
            assert version in matches, (name, matches, version)
        assert digest(path)==manifest['sha256'][name], 'edited base file '+name
        print(name, 'matches snapshot', ','.join(matches) if snapshots else version+' (manifest)', flush=True)
    return manifest


def compiler():
    pin=os.environ['K_PIN']
    assert re.fullmatch('[0-9a-f]{40}',pin) and pin==os.environ.get('LASER_PIN',pin)
    return dict(compiler=pin, compiler_sha256=digest(shutil.which(os.environ['LASER'])),
                lean_checker_sha256=digest(shutil.which(os.environ['LASER_LEAN_CHECK'])))


def wasm_linker(work):
    cc=os.environ['LASER_WASM_CC']
    major=subprocess.check_output([cc,'-dumpversion'],text=True).strip().split('.')[0]
    names=['wasm-ld','wasm-ld-'+major]
    candidates=[]
    if os.environ.get('WASM_LD'):
        candidates.append(('WASM_LD',shutil.which(os.environ['WASM_LD'])))
    else:
        # Some Linux clang packages request wasm-ld-N instead of wasm-ld.
        if shutil.which('rustc'):
            root=Path(subprocess.check_output(['rustc','--print','sysroot'],text=True).strip())
            verbose=subprocess.check_output(['rustc','-vV'],text=True)
            host=re.search('^host: (.+)$',verbose,re.M)[1]
            tools=root/'lib/rustlib'/host/'bin'
            # The gcc-ld wrapper finds rust-lld relative to argv[0].
            # Link the real binary so both clang spellings work in scratch.
            candidates.append(('rustc rust-lld',tools/'rust-lld'))
        candidates.extend((name,shutil.which(name)) for name in names)
    for kind, path in candidates:
        if not path or not os.access(path,os.X_OK):
            continue
        directory=work/'linkers'
        directory.mkdir(exist_ok=True)
        for name in names:
            link=directory/name
            link.unlink(missing_ok=True)
            link.symlink_to(Path(path).absolute())
        os.environ['PATH']=str(directory)+os.pathsep+os.environ['PATH']
        version=subprocess.check_output([directory/'wasm-ld','--version'],text=True).strip()
        print('Wasm linker',kind,version,flush=True)
        return dict(provider=kind,version=version,names=names)
    raise RuntimeError('Set WASM_LD to a WebAssembly linker or use a Rust sysroot with rust-lld')


if __name__=='__main__':
    print(json.dumps(compiler()))
