"""Validate vendors and build the production graph without loading a Rust harness."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
from production import through


def vendors():
    newest = max(p for p in Path('../base/snapshot').iterdir() if p.name.isdigit())
    result = {}
    for folder in sorted(Path('.').glob('**/vendor/base')):
        for path in sorted(folder.rglob('*.lsrk')):
            other = newest / path.relative_to(folder)
            assert other.read_bytes() == path.read_bytes(), (path, other)
            print(path, 'matches', newest.name, flush=True)
            result[str(path)] = hashlib.sha256(path.read_bytes()).hexdigest()
    assert result
    return dict(snapshot=newest.name, files=result)


if __name__ == '__main__':
    out = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'forma-export-build'
    out.mkdir(exist_ok=True, parents=True)
    record = dict(vendors=vendors(), compiler=os.environ['K_PIN'])
    source = out/'export.lsrk'
    source.write_text(through('export'))
    record['sha256'] = hashlib.sha256(source.read_bytes()).hexdigest()
    for target, options in [('native64', ['--static-lib', out/'libexport.a', '--emit-abi',out]),
                            ('wasm32', ['--target=wasm32', '-o', out/'export.wasm'])]:
        data=json.loads(subprocess.check_output([os.environ['LASER'], 'build', source,
                           '--lean', '--release', *options, '--json']))
        assert data['ok'] and data['verification_mode']=='lean4'
        record[target]=dict(approved=data['lean_approved'], residual=data['lean_total']-data['lean_approved'])
        print(target, record[target],flush=True)
    (out/'build.json').write_text(json.dumps(record,indent=2)+'\n')
