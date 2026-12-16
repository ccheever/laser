"""Diagnose the missing .git failure without changing the Rust reference."""
import os,subprocess,json
from pathlib import Path

def retry(root,work,tree,env):
    repo=work/'stamp.git'
    if not repo.exists():
        subprocess.run(['git','init','--quiet','--bare',repo],check=True)
    base=work/'providers'
    entries=[]
    for linked in [False,True]:
        settings=dict(env,GIT_DIR=str(repo),GIT_WORK_TREE=str(tree))
        args=['cargo','test','--offline','--locked']
        if linked:
            args+=['--config','profile.test.package.exact-apple-tool.codegen-units=251']
            settings.update(ORIGIN_LINK='1',ORIGIN_WORK=str(base),RUSTC_WRAPPER=str(root/'oracle/driver.py'))
        args+=['-p','exact-apple-tool','--lib','--','--exact','build::prebuilt::tests::recording_rows_do_not_change_the_image_source_stamp']
        r=subprocess.run(args,cwd=tree,env=settings,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        output=r.stdout[-1000:].replace(str(tree),'$TREE').replace(str(work),'$WORK').replace(env['CARGO_TARGET_DIR'],'$TARGET')
        print(output,flush=True)
        entries.append(dict(command=' '.join(args),linked=linked,exit=r.returncode,tail=output))
    (root/'stamp.json').write_text(json.dumps(entries,indent=2)+'\n')
    assert all(s['exit']==0 and '1 passed;' in s['tail'] for s in entries)
    return entries
if __name__=='__main__':
    retry(Path.cwd(),Path(os.environ['ORIGIN_WORK']),Path(os.environ['RUST_TREE']),dict(os.environ))
