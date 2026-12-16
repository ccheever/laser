"""Stage the shared mail graph and its private native owner projection."""
from pathlib import Path
import os
import re
import subprocess
import sys

delivery = Path(__file__).resolve().parents[1]
core = delivery.parent
sys.path.insert(0, str(core/'oracle'))
from base.mail_provider import source
from shared import internal


def stage(folder):
    folder.mkdir(exist_ok=True)
    provider = core/'shared/mail.lsrk'
    sibling = folder/'mail.lsrk'
    if not sibling.exists():
        os.link(provider, sibling)
    assert sibling.samefile(provider)
    ops = source(core)
    (folder/'mail_ops.lsrk').write_text(ops)
    subprocess.run([sys.executable, core/'oracle/base/shape.py', core], cwd=folder, check=True)
    client = (delivery/'detached.lsrk').read_text()
    (folder/'detached.lsrk').write_text(client)
    # --owner accepts only declaration siblings. Use Core's own projection
    # for this entry and keep the imports intact in both portable tests.
    data = (folder/'data_shape.lsrk').read_text()
    helpers = []
    for name in ('base_scalar','base_validate','gd_utf8'):
        body, = re.findall(r'^pub (fn '+name+r'\(.*\n(?:\t.*\n)+)', data, re.M)
        helpers.append(body)
    code = '\n'.join([*helpers, ops.replace('pub ', ''), internal(provider),
                       client[client.index('// A single detached'):]])
    return code


def build(out):
    folder = out.resolve()/'detached'
    binding = folder/'abi/transfer.rs'
    archive = folder.parent/'libdetached.a'
    entry = folder/'transfer.lsrk'
    code = stage(folder)
    if binding.is_file() and archive.is_file():
        assert entry.read_text() == code
    else:
        entry.write_text(code)
        laser = os.environ['LASER']
        with (folder/'verify.json').open('w') as log:
            subprocess.run([laser, 'verify', entry.name, '--target=native64', '--lean', '--json'],
                           cwd=folder, stdout=log, check=True)
        subprocess.run([laser, 'build', entry.name, '--owner', 'GcDetached', '--release', '--lean',
                        '--emit-abi', 'abi', '--static-lib', archive], cwd=folder, check=True)
    return binding


if __name__ == '__main__':
    print(build(Path(sys.argv[1])))
