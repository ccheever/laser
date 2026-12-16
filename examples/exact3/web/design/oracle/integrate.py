import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from stage import root, work
from harvest import tree

web='exact-static-web'
routes='exact-web-routes-check'
targeted=['--test','token_edits','--test','token_shape']
dest=work/'workspace'

def stage_tree():
    dest.mkdir(exist_ok=True)
    forma=dest/'forma'
    if forma.is_dir() and not forma.is_symlink():
        shutil.copytree(tree/'forma',forma,dirs_exist_ok=True,symlinks=True)
        (forma/'src/lib.rs').touch()
    for path in tree.iterdir():
        if path.name not in ('web','target','.git') and not (dest/path.name).exists() and not (dest/path.name).is_symlink():
            (dest/path.name).symlink_to(path,target_is_directory=path.is_dir())
    (dest/'target').mkdir(exist_ok=True)
    shutil.copytree(tree/'web',dest/'web',dirs_exist_ok=True,symlinks=True)
    (dest/'web/src/lib.rs').touch()

def execute(label,linked=False,package=web,extra=()):
    env=dict(os.environ,CARGO_PROFILE_TEST_DEBUG='0',RUST_TEST_THREADS='2',
             NODE_OPTIONS='--require="'+str(root.parent/'oracle/tempdir.cjs')+'"')
    if linked:
        if label!='bypass' and not label.startswith('probe-'):
            from witness import verify
            variant='owners' if env.get('DESIGN_LOG') else 'scoped' if env.get('DESIGN_FORMA') else 'broad'
            verify(variant,dest/'web/src')
        path=work/(label+'.trace')
        path.unlink(missing_ok=True)
        env.update(DESIGN_WITNESS=str(path))
        lib=str(work/'liblinked_design.rlib')
        env.update(RUSTC_WRAPPER=str(root/'oracle/adapter/wrapper.py'),WEB_RLIB=lib,
                   RUSTDOCFLAGS='-L dependency='+str(work)+' --extern design='+lib)
    block=['sandbox-exec','-p','(version 1)(allow default)(deny network*)'] if platform.system()=='Darwin' else [sys.executable,'-B',root.parent/'oracle/offline.py']
    command=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*extra]
    print(label,*command,flush=True)
    log=work/(label+'.log')
    with log.open('w') as f:
        proc=subprocess.run([*block,*command],cwd=dest,env=env,stdout=f,stderr=subprocess.STDOUT)
    text=log.read_text(errors='replace')
    rows=[]
    for part in re.split(r'(?m)^ +(?:Running |Doc-tests )',text):
        counts=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',part)
        if counts: rows.append(counts[-1])
    if not rows: raise RuntimeError(text[-2800:])
    ok,bad,ignored=map(sum,zip(*(map(int,r) for r in rows)))
    failures=re.findall(r'^---- (\S+) stdout ----\n.*?(?=^---- \S+ stdout ----$|^failures:$|^test result:|\Z)',text,re.M|re.S)
    result=dict(command=' '.join(command),exit=proc.returncode,passed=ok,failed=bad,ignored=ignored,binaries=len(rows),failures=sorted(failures))
    if proc.returncode:
        folder=root/'oracle/failures'
        folder.mkdir(exist_ok=True)
        report='\n'.join(re.findall(r'^---- \S+ stdout ----\n.*?(?=^---- \S+ stdout ----$|^failures:$|^test result:|\Z)',text,re.M|re.S))
        if not report: report=text[-2500:]
        for key in ('TMPDIR','CARGO_TARGET_DIR','RUST_TREE','LANE_ROOT','HOME'):
            if os.getenv(key): report=report.replace(os.environ[key],'$'+key)
        report=re.sub(r"^(thread '[^']+') \(\d+\)",r'\1',report,flags=re.M)
        (folder/(label+'.txt')).write_text('\n'.join(s.rstrip() for s in report.splitlines()).strip()+'\n')
        result['output']='oracle/failures/'+label+'.txt'
    print(label,ok,bad,ignored,flush=True)
    (work/(label+'.json')).write_text(json.dumps(result,indent=2))
    return result

if __name__=='__main__':
    stage_tree()
    execute('reference',extra=targeted)
