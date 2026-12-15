"""Paired release CLI measurements. Use a separate offline Cargo target."""
from pathlib import Path
import json
import os
import platform
import random
import re
import shutil
import statistics
import subprocess
import sys
import time
from integration import install,refresh_stock
from join import groups,stitch
import run


def build():
    work=run.work
    oracle=run.oracle
    paths,pending=stitch(work,groups())
    info=json.loads(run.run(run.laser,'build','joined.lsrk','--release','--lean',
                            '--emit-abi','abi','--static-lib','libmanual.a','--json'))
    assert info['ok'] and info['verification_mode']=='lean4'
    os.environ.pop('XCLI_BUILD',None)
    os.environ.pop('CARGO_PROFILE_RELEASE_LTO',None)
    target=Path(os.environ['CARGO_TARGET_DIR'])/'xcli'/'shipping'
    os.environ['CARGO_TARGET_DIR']=str(target)
    original=work/'workspace'
    shutil.copytree(run.tree,original,symlinks=True,
        ignore=lambda p,ns: {'.git','target'} if Path(p)==run.tree else set())
    refresh_stock(run.tree,original)
    assert 'lto = "thin"' in (original/'Cargo.toml').read_text()
    command=['cargo','build','--offline','--locked','--release','-p','exact-cli','--bin','exact']
    bins={}
    for version in ['rust','adapter']:
        if version=='adapter':
            os.environ['XCLI_BUILD']=str(work)
            install(oracle,work,original)
        print('Compiling',version,'with workspace release settings',flush=True)
        subprocess.run(command,cwd=original,check=True)
        binaries=work/version
        binaries.mkdir()
        bins[version]=binaries/'exact'
        shutil.copy2(target/'release/exact',bins[version])
    assert bins['rust'].read_bytes()!=bins['adapter'].read_bytes()
    return bins,dict(compiler=run.report['compiler'],exact3=run.report['exact3'],
        rustc=run.run('rustc','--version').strip(),host=platform.platform(),
        commands=run.report['commands'],cargo=command,sources=paths,pending=pending,
        profile='release, workspace ThinLTO',bytes={k:v.stat().st_size for k,v in bins.items()})


def observe(binary,args):
    files=[Path('stdout'),Path('stderr')]
    with files[0].open('wb') as out,files[1].open('wb') as err:
        actions=[(os.POSIX_SPAWN_DUP2,out.fileno(),1),(os.POSIX_SPAWN_DUP2,err.fileno(),2)]
        start=time.perf_counter_ns()
        pid=os.posix_spawn(str(binary),['exact',*args,'--json'],os.environ,file_actions=actions)
        _,code,usage=os.wait4(pid,0)
        ns=time.perf_counter_ns()-start
    assert os.WIFEXITED(code)
    exitcode=os.WEXITSTATUS(code)
    assert exitcode!=0 if args==['hepl'] else exitcode==0
    raw,stderr=(p.read_bytes() for p in files)
    result=json.loads(raw)
    assert result['exit_code']==exitcode and not stderr
    assert type(result['receipt']['elapsed_ms']) is int
    # Replace only the clock field. All surrounding whitespace must agree.
    normalized,n=re.subn(rb'("elapsed_ms": )\d+',rb'\g<1>0',raw)
    assert n==1
    if args==['hepl']:
        assert result['findings'][0]['id']=='cli.unknown-verb'
    rss=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
    return (normalized,stderr,exitcode),dict(ns=ns,rss_bytes=rss)


def measure(bins,report):
    cwd=Path.cwd()
    sandbox=run.work/'empty'
    sandbox.mkdir(exist_ok=True)
    os.chdir(sandbox)
    os.environ.pop('EXACT3_FEEDBACK_SESSION',None)
    os.environ['EXACT3_FEEDBACK_CONFIG_DIR']=str(run.work/'config')
    os.environ['EXACT3_FEEDBACK_AUTO_SEND']='0'
    rng=random.Random(20261215)
    median=statistics.median
    report['workloads']=[]
    for args in [['help'],['help','build'],['--version'],['hepl'],['ops','help'],['ops'],['explain'],['explain','cli.unknown-verb']]:
        reference,_=observe(bins['rust'],args)
        assert observe(bins['adapter'],args)[0]==reference
        samples=[]
        for i in range(15):
            order=['rust','adapter','control']
            if i%2:
                order=['control','adapter','rust']
            sample={}
            for kind in order:
                actual,sample[kind]=observe(bins['rust' if kind=='control' else kind],args)
                assert actual==reference,(kind,args)
            samples.append(sample)
        record=dict(argv=args+['--json'],exit=reference[2],normalized_bytes=len(reference[0]))
        for kind in ['rust','adapter','control']:
            ratios=[100*(s[kind]['ns']/s['rust']['ns']-1) for s in samples]
            draws=sorted(median(rng.choices(ratios,k=len(samples))) for _ in range(10000))
            record[kind]=dict(ns=median(s[kind]['ns'] for s in samples),
                rss_bytes=max(s[kind]['rss_bytes'] for s in samples),
                percent=median(ratios),low=draws[249],high=draws[9749])
        print(record,flush=True)
        record['samples']=samples
        report['workloads'].append(record)
    os.chdir(cwd)
    (run.oracle/'process.json').write_text(json.dumps(report,indent=2)+'\n')


if __name__=='__main__':
    print('Process work',run.work,flush=True)
    bins,report=build()
    (run.work/'process-build.json').write_text(json.dumps(report))
    measure(bins,report)
    shutil.rmtree(run.work)
