"""Time the same nine unmodified library cases, including process startup."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from results import environment,runner

cases=[name for name in Path('oracle/cases.txt').read_text().splitlines()
       if '::tests::' in name]
assert len(cases)==9

def stage(work,log,lang):
    text=(work/log).read_text()
    binary,=re.findall(r'Running unittests src/lib.rs \(([^\n]+)\)',text)
    assert Path(binary).is_file()
    dest=work/('pages-'+lang)
    shutil.copy(binary,dest)
    names=subprocess.check_output(['nm',str(dest)],text=True)
    assert ('laser_web_shapes_emit' in names)==(lang=='k')
    return dict(log=log,sha256=hashlib.sha256(dest.read_bytes()).hexdigest())

def sample(work,lang):
    tree=work/('workspace' if lang=='k' else 'stock-tree')
    exe=str(work/('pages-'+lang))
    prefix=runner()
    if prefix: prefix[-1]=str(Path(prefix[-1]).resolve())
    args=prefix+[exe,'--exact',*cases,'--test-threads=1']
    env=environment()
    with tempfile.TemporaryFile() as stream:
        start=time.monotonic_ns()
        child=subprocess.Popen(args,env=env,cwd=tree/'web',stdout=stream,stderr=subprocess.STDOUT)
        _,status,usage=os.wait4(child.pid,0)
        elapsed=time.monotonic_ns()-start
        child.returncode=os.waitstatus_to_exitcode(status)
        stream.seek(0)
        output=stream.read().decode()
        assert child.returncode==0 and all('test '+case+' ... ok' in output for case in cases),output
    rss=usage.ru_maxrss if sys.platform=='darwin' else usage.ru_maxrss*1024
    return dict(elapsed_ns=elapsed,peak_rss_bytes=rss)

def measure(work,meta):
    pairs=[]
    for i in range(10):
        order=['k','rust'] if i%2 else ['rust','k']
        pair={lang:sample(work,lang) for lang in order}
        print(i,pair,flush=True)
        if i: pairs.append(pair)
    ratios=sorted(p['k']['elapsed_ns']/p['rust']['elapsed_ns'] for p in pairs)
    result=dict(compiler=os.environ['K_PIN'],reference=os.environ['EXACT3_PIN'],cases=cases,
            command='pages-{k,rust} --exact <cases> --test-threads=1',
            profile='Cargo test, debug=0, release K',binaries=meta,samples=pairs,
            medians={key:{lang:statistics.median(p[lang][key] for p in pairs) for lang in order}
                     for key in pair['rust']},paired_ratio=dict(low=ratios[1],median=ratios[4],high=ratios[7]))
    Path('pages.json').write_text(json.dumps(result,indent=2)+'\n')

def rerun(work,run):
    from combined import combined
    from overlay import suites
    combined(work,run)
    linked=suites(work,False,run)
    assert all(not row['exit'] for row in linked.values())
    meta={'k':stage(work,'focused0.log','k')}
    tree=work/'stock-tree'
    rust=Path(os.environ['RUST_TREE'])
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    shutil.rmtree(tree/'web/src')
    shutil.copytree(rust/'web/src',tree/'web/src')
    shutil.copyfile(rust/'web/build.rs',tree/'web/build.rs')
    cmd=runner()+['cargo','test','--offline','--locked','--manifest-path',str(tree/'Cargo.toml'),
                  '-p','exact-static-web','--lib','--','--exact',*cases]
    (work/'pages.log').write_text(run(*cmd,env=environment()))
    meta['rust']=stage(work,'pages.log','rust')
    measure(work,meta)
