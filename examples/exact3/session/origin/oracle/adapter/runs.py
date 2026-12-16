import hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from .tools import configure
from .browser import browser
from .counts import totals

def prepare(tree,work):
    site=work/'tree'
    if site.exists():
        shutil.rmtree(site)
    shutil.copytree(tree,site,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    # copytree preserves timestamps. An earlier scratch vector build may
    # otherwise look newer than the restored stock module at the same path.
    for name in ('session/src/origin.rs','session/src/origin/observed.rs',
                 'engine/origin-start/src/lib.rs','engine/origin-start/src/refused.rs'):
        p=site/name
        assert p.read_bytes()==(tree/name).read_bytes()
        p.touch()
    return site

def environment(work):
    site=work/'tree'
    temp=work.parent.parent/'so'
    temp.mkdir(exist_ok=True)
    os.environ.update(TMPDIR=str(temp),EXACT_SESSION_TEST_PREBUILT='1')
    os.environ.pop('RUST_TEST_THREADS',None)
    if os.getenv('LANE_ROOT') and platform.system()=='Darwin':
        lane=Path(os.environ['LANE_ROOT']).resolve()
        runner=work/'runner'
        runner.write_text('''#!/usr/bin/env bash
source "$LANE_ROOT/lane-env.sh"
exec /usr/bin/sandbox-exec -f "$SES_ORIGIN_PROFILE" "$@"
''')
        runner.chmod(0o755)
        profile=work/'guard.sb'
        profile.write_text(f'(version 1) (allow default) (deny file-write*) (allow file-write* (subpath "{lane}") (literal "/dev/null")) (deny network-outbound (remote ip)) (deny network-bind (local ip))\n')
        os.environ['SES_ORIGIN_PROFILE']=str(profile)
        host=subprocess.check_output(['rustc','-vV'],text=True).split('host: ')[1].split()[0]
        os.environ['CARGO_TARGET_'+host.upper().replace('-','_')+'_RUNNER']=str(runner)
    return dict(browser=browser(site),typescript=configure(work))

def execute(work,phase,name,*args):
    cmd=['cargo',args[0],'--offline','--locked',*args[1:]]
    print(phase,' '.join(cmd),flush=True)
    log=work/(phase+'_'+name+'.log')
    with log.open('w') as f:
        rc=subprocess.call(cmd,cwd=work/'tree',stdout=f,stderr=subprocess.STDOUT)
    text=log.read_text(errors='replace')
    if name in ('session','hourly'):
        assert 'origin::ses_origin_oracle::' not in text, 'stale private test binary in '+phase
    row=dict(command=' '.join(cmd),exit=rc)
    if args[0]=='test':
        if '--ignored' in args:
            row['passed']=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',text)))
        else:
            try: row.update(totals(text))
            except AssertionError: row.update(count_error=True)
        row['origin']=sorted(re.findall(r'^test ((?:origin_tests|origin)::\S+) \.\.\. ok$',text,re.M))
    if rc:
        detail=text[text.index('\nfailures:\n'):] if '\nfailures:\n' in text else text[-3500:]
        row['output']=detail.replace(str(work.parent.parent),'$SCRATCH')
    print(phase,name,rc,row.get('passed'),row.get('failed'),flush=True)
    return row

def suite(tree,work,phase):
    log=environment(work)
    for p in (tree/'session/src').glob('origin_tests*'):
        for path in sorted(p.rglob('*.rs')) if p.is_dir() else [p]:
            assert path.read_bytes()==(work/'tree'/path.relative_to(tree)).read_bytes()
    for name,cmd in [
      ('cli',['build','-p','exact-cli','--bins']),
      ('session',['test','--no-fail-fast','-p','exact-session','--','--test-threads=1']),
      ('hourly',['test','-p','exact-session','--lib','--','--ignored','origin_tests::','--test-threads=1']),
      ('host',['test','--no-fail-fast','-p','exact-session-host-engine','--','--test-threads=1']),
      ('dependent',['test','--no-fail-fast','-p','exact-engine-js-carrier','--','--test-threads=1'])]:
        log[name]=execute(work,phase,name,*cmd)
        (work/(phase+'.json')).write_text(json.dumps(log,indent=2)+'\n')
    return log
