"""Build both production targets without the Rust checkout or test drivers."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from groups import assemble, production_source, release_commands
from join import src


def main():
    target = os.environ.get('CARGO_TARGET_DIR')
    if target:
        Path(target).mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix='lower.build.', dir=target)).resolve()
    print('scratch', work, flush=True)
    inputs = assemble()
    source, paths = production_source(work, *inputs)
    api=(work/'api.lsrk').read_bytes()
    print('Combined library', len(paths), 'K inputs', flush=True)
    shutil.copyfile(src/'types.lsrk', work/'types.lsrk')
    (work/'combined.lsrk').write_text(source)
    native, wasm = release_commands(os.environ['LASER'], emit_abi=False)
    for command, output in ((native, 'libcombined.a'), (wasm, 'combined.wasm')):
        print('Building', output, flush=True)
        subprocess.run(command, cwd=work, env=dict(os.environ, TMPDIR=str(work)), check=True)
        if not (work/output).stat().st_size:
            raise SystemExit(f'Empty build output: {output}')
    if assemble()!=inputs or (work/'combined.lsrk').read_text()!=source:
        raise SystemExit('joined sources changed during build')
    if (work/'api.lsrk').read_bytes()!=api or production_source(work, *inputs)!=(source, paths):
        raise SystemExit('production inputs changed during build')
    if (work/'api.lsrk').read_bytes()!=api:
        raise SystemExit('kernel API changed during build')
    hashes = {name: hashlib.sha256((work/name).read_bytes()).hexdigest()
              for name in ('types.lsrk', 'api.lsrk', 'combined.lsrk', 'libcombined.a', 'combined.wasm')}
    (work/'build.json').write_text(json.dumps(dict(paths=paths, sha256=hashes), indent=2)+'\n')
    print('Joined native and wasm32 builds passed', flush=True)


if __name__ == '__main__':
    main()
