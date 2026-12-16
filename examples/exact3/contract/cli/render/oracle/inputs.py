"""Validate the shared vendor tree and constrain the lead's scratch cache to exact matches."""
import hashlib
import json
import os
from pathlib import Path
import subprocess

cli = Path(__file__).resolve().parents[2]
work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'contract-check'
modules = ('cap','diff','excerpt')


def digest(value):
    return hashlib.sha256(json.dumps(value,sort_keys=True).encode()).hexdigest()


def snapshot():
    root = cli/'../../base/snapshot'
    newest = max((d for d in root.iterdir() if d.name.isdigit()),key=lambda d:int(d.name))
    vendor = cli/'vendor/base'
    files = {}
    for path in sorted(vendor.rglob('*.lsrk')):
        name = path.relative_to(vendor).as_posix()
        data = path.read_bytes()
        if not (newest/name).is_file() or (newest/name).read_bytes()!=data:
            raise RuntimeError(f'vendor/base/{name} differs from snapshot {newest.name}')
        files[name] = hashlib.sha256(data).hexdigest()
    assert files and {'fields.lsrk','number.lsrk','text.lsrk'} <= files.keys()
    return dict(snapshot=newest.name,files=len(files),sha256=digest(files))


def compiler():
    if 'KPORT' in os.environ:
        return (Path(os.environ['KPORT'])/'compiler-pin').read_text().strip()
    if 'LASER_PIN' in os.environ:
        return os.environ['LASER_PIN']
    return subprocess.check_output(['git','rev-parse','HEAD'],text=True,
                                   cwd=Path(os.environ['LASER']).resolve().parent).strip()


def key(meta, vendor):
    # The lead's inputs hash covers the implementation, generated tests,
    # import closure, transcripts, kmutate executable and replay command.
    return digest([meta['inputs'],meta['compiler_pin'],meta['exact3_pin'],vendor['sha256']])


def prepare():
    vendor = snapshot()
    print('vendor/base',vendor['files'],'files match snapshot',vendor['snapshot'])
    pin = compiler()
    for module in modules:
        path = work/(module+'-audit.json')
        if not path.exists():
            continue
        meta = json.loads(path.read_text())
        if meta['compiler_pin']!=pin or meta.get('render_key')!=key(meta,vendor):
            path.unlink()
        elif 'replay' in meta:
            # The shared sampler also allows a hit ignoring imported modules.
            # Remove only that fallback from this lane's scratch metadata.
            del meta['replay']
            path.write_text(json.dumps(meta))


def record(data):
    vendor = data['vendor_base'] = snapshot()
    rows = {s['name']:s for s in data['rungs']['2']}
    for module in modules:
        step = rows.get('audit_'+module)
        path = work/(module+'-audit.json')
        if not step or not path.exists():
            data['failed_steps'].append('missing audit '+module)
            continue
        meta = json.loads(path.read_text())
        if (step['audit_pin']!=data['compiler_pin'] or meta['compiler_pin']!=step['audit_pin']
                or step['inputs_sha256']!=meta['inputs'] or 'current_inputs_sha256' in step):
            data['failed_steps'].append('stale audit '+module)
            continue
        meta['render_key'] = step['sample_sha256'] = key(meta,vendor)
        path.write_text(json.dumps(meta))


if __name__=='__main__':
    prepare()
