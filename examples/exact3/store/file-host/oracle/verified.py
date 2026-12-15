"""Optional local reuse between successive lead joins. Default checks rerun."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

def fingerprint(group):
    import run
    paths=[Path('check.sh'),Path('types.lsrk')]
    paths.extend(p for p in Path('oracle').rglob('*') if p.name not in ('group.py',) or group!='core')
    paths.extend(p for p in Path(group).rglob('*') if p.suffix not in ('.md','.csv','.json'))
    if group!='core':
        import links
        for p in Path(group).glob("*.lsrk"):
            paths.extend(links.graph(p.read_text()).values())
    if group=='core':
        paths.extend(Path(p) for p in Path('core/join.txt').read_text().splitlines() if p.startswith('vendor/'))
        paths.extend(map(Path,['vendor/api/store.lsrk','vendor/web/types.lsrk']))
    elif Path(group,'oracle/imports.txt').exists():
        paths.extend(Path(line.split()[0]) for line in Path(group,'oracle/imports.txt').read_text().splitlines())
    paths.append(run.reference.parent/'rust-toolchain.toml')
    for name in 'api files faults collection collection-api conformance web web-host memory file-host sqlite reader'.split():
        paths.extend((run.reference/name).rglob('*'))
    paths.extend(Path(os.environ[k]) for k in ('LASER','LASER_LEAN_CHECK'))
    key=hashlib.sha256()
    for p in sorted(set(paths)):
        if p.is_file() and '__pycache__' not in p.parts:
            key.update(str(p).encode()+b'\0'+hashlib.sha256(p.read_bytes()).digest())
    key.update(str((run.pin,run.evidence['host'],sys.version)).encode())
    for tool in ('cargo','rustc'):
        key.update(subprocess.check_output([tool,'--version','--verbose']))
    return key.hexdigest()


def stamp(group):
    return Path(os.environ['CARGO_TARGET_DIR'])/'file_host_checks'/(group+'.json')


def valid(group):
    path=stamp(group)
    evidence=Path(group,'evidence.json')
    if not path.is_file() or not evidence.is_file():return False
    return json.loads(path.read_text())==[fingerprint(group),hashlib.sha256(evidence.read_bytes()).hexdigest()]


if __name__=='__main__':
    g=sys.argv[1]
    key=fingerprint(g)
    if g=='core':
        cmd=['oracle/run.py']
    else:
        cmd=['oracle/group.py',g]
    env=dict(os.environ)
    dest=stamp(g)
    dest.parent.mkdir(exist_ok=True)
    dest.unlink(missing_ok=True)
    if g!='core':
        target=Path(os.environ['CARGO_TARGET_DIR'])/'file_host_groups'/g
        target.mkdir(parents=True,exist_ok=True)
        env['CARGO_TARGET_DIR']=str(target)
    subprocess.run([sys.executable,'-B',*cmd],env=env,check=True)
    assert key==fingerprint(g),'inputs changed during check'
    dest.write_text(json.dumps([key,hashlib.sha256(Path(g,'evidence.json').read_bytes()).hexdigest()]))
