"""Test the public release interface using only a vendored file and its importer."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from test_report import completed


def check_shared(fast=False):
    env=os.environ.copy()
    if 'MAC_TEST_SDK' in env:
        env['SDKROOT']=env['MAC_TEST_SDK']
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        for p in (Path('shared/release.lsrk'),Path('oracle/release_client.lsrk')):
            shutil.copyfile(p,root/p.name)
        def laser(*args):
            proc=subprocess.run([env['LASER'],*args,'--json'],cwd=root,env=env,capture_output=True,text=True)
            if proc.returncode:
                sys.exit(proc.stdout[:1600]+proc.stderr[:1000])
            report=json.loads(proc.stdout)
            assert report['ok']
            return report
        src='release_client.lsrk'
        tests=completed(laser('test',src),root/src,selected=src)
        data=dict(passed=tests['passed'],arms=tests['arms'],
                  sha256=hashlib.sha256((root/'release.lsrk').read_bytes()).hexdigest())
        if fast:return data
        for target,flags in [('native',['--static-lib','libclient.a']),
                             ('wasm32',['--target=wasm32','--wasm-export','laser_mac_release_client','-o','portable.wasm'])]:
            info=laser('build',src,'--release','--lean',*flags)
            assert info['verification_mode']=='lean4'
            data[target]=dict(approved=info['lean_approved'],residual=info['lean_total']-info['lean_approved'])
        (root/'cases.json').write_text('["mac_release_client"]')
        shutil.copyfile('oracle/portable.cjs',root/'portable.cjs')
        assert subprocess.check_output(['node','portable.cjs'],cwd=root).strip()==b'1'
        data['wasm32']['passed']=tests['passed']
        return data


if __name__=='__main__':
    print(json.dumps(check_shared('fast' in sys.argv),indent=2))
