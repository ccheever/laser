import json, os, re, shutil, subprocess
from pathlib import Path
def controls(root,work,cargo):
    src=root/'loop/src/hourly'
    data=next(n for op,s,n in map(json.loads,Path('oracle/vectors.jsonl').read_text().splitlines()) if op=='directory' and s=='side')
    (src/'art_side.txt').write_text(data)
    shutil.copyfile('oracle/private.txt',src/'art_private.txt')
    with (src/'artifacts.rs').open('a') as f:
        f.write('\n'+Path('oracle/adapter/probe.rs').read_text())
    abi=src/'art_abi.rs'
    entries=[]
    def intercept(m):
        entries.append(m[1])
        return m[0]+'\n    if std::env::var("ART_SKIP").as_deref()==Ok("'+m[1]+'") {return Err(LaserError::Fail(777));}\n'
    abi.write_text(re.sub(r'pub fn (lo_artifacts_\w+)\([^\n]*\{',intercept,abi.read_text()))
    cmd=cargo+['--message-format=json','--no-run']
    build=subprocess.run(cmd,cwd=root,capture_output=True,text=True)
    assert build.returncode==0,build.stderr[-1000:]+build.stdout[-2200:]
    exe=next(info['executable'] for info in map(json.loads,build.stdout.splitlines()) if info.get('executable'))
    for name in ['']+entries:
        result=subprocess.run([exe,'artifact_binding_contract'],cwd=root/'loop',env=dict(os.environ,ART_SKIP=name),capture_output=True,text=True)
        if not name:
            assert result.returncode==0 and '1 passed' in result.stdout,result.stdout
        else:
            assert result.returncode!=0 and 'Fail(777)' in result.stdout,(name,result.stdout)
    assert entries
    return entries
