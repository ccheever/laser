"""Run the pinned sources from a scratch tree with SDK fixtures available."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

root = Path(os.environ['CARGO_TARGET_DIR']).resolve().parent/'gallery-suite'
tree = root/'tree'
original = Path(os.environ['RUST_TREE']).resolve()
source = tree/'contract/cli/src'
work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'cli-gallery'


def stock():
    root.mkdir(exist_ok=True)
    if not tree.exists():
        shutil.copytree(original,tree,symlinks=True,
                        ignore=lambda p,n:['.git','target'] if Path(p)==original else [])
        subprocess.run(['git','init','-q'],cwd=tree,check=True)
        subprocess.run(['git','add','-f','.'],cwd=tree,check=True)
    build=source.parent/'build.rs'
    if build.exists() and not (original/'contract/cli/build.rs').exists():
        build.unlink()
    for name in ('lib.rs','gallery.rs','gallery/inert.rs','previews.rs'):
        shutil.copyfile(original/'contract/cli/src'/name,source/name)


def suite(mode):
    reuse=len(sys.argv)>2 and sys.argv[2]=='reuse'
    if not reuse:
        stock()
    if mode!='stock' and not reuse:
        from adapter.install import install
        install(source,work)
    env=dict(os.environ,TMPDIR=str(root),CARGO_TARGET_DIR=str(tree/'target'),
             CARGO_PROFILE_TEST_DEBUG='0')
    env.pop('CARGO_MANIFEST_DIR',None)
    if mode!='stock':
        helper=Path(__file__).resolve().parents[2]/'oracle/adapter/compiler.py'
        env.update(CLI_WORK=str(work),RUSTC_WRAPPER=str(helper),
                   RUSTDOCFLAGS=f'-Ldependency={work} --extern cli_k={work}/libcli_k.rlib')
    if len(sys.argv)>2:
        cmd=['cargo','test','--offline','--locked','-p','contract','--lib','--test','it','--test','vnext','--',
             'gallery::','visual::','llp1223_multifile_why_and_verified_previews','--test-threads=2']
        if mode!='stock':
            trace=root/'placement.log'
            trace.write_text('')
            env['CLI_GALLERY_TRACE']=str(trace)
            driver=root/'driver.log'
            driver.write_text('')
            env['CLI_GALLERY_DRIVER_TRACE']=str(driver)
        result=subprocess.run(cmd,cwd=tree,env=env)
        if mode!='stock':
            from collections import Counter
            hits=Counter(row.split('\t')[0] for row in trace.read_text().splitlines())
            tests=(original/'contract/cli/tests/it/gallery.rs').read_text()
            for case in tests.split('#[test]')[1:]:
                name=case.split('fn ',1)[1].split('(',1)[0]
                key='contract gallery' if '.arg("gallery")' in case else 'gallery::'+name
                print('placement hits',name,hits[key],flush=True)
                assert hits[key]>0,'missing K scope call for '+name
            calls=Counter(driver.read_text().splitlines())
            visual=(original/'contract/cli/tests/it/visual.rs').read_text()
            for name in re.findall(r'#\[test\]\s*fn (\w+)\(',visual):
                n=calls['visual::'+name]
                print('driver hits',name,n,flush=True)
                assert n>0,'missing K driver call for '+name
        sys.exit(result.returncode)
    result=subprocess.run(['cargo','test','--offline','--locked','--no-fail-fast',
                            '-p','contract','-p','exact-agent-mcp','--','--test-threads=2'],
                           cwd=tree,env=env)
    sys.exit(result.returncode)


if __name__=='__main__':
    suite(sys.argv[1])
