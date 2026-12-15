"""Replay the reviewer's 12 changes against the committed vector suite."""
from pathlib import Path
import os, re, shutil, subprocess, sys, tempfile

# Original file, source line, needle and replacement in the reviewed program.
changes = [
    ('reload',6,'n>4294967283','n>=4294967283'),
    ('reload',24,'if not gd_utf8(text)','if false'),
    ('reload',87,'0..<src.len','1..<src.len'),
    ('names',39,'a: keys.tail(a).take(b-a), b: name','a: name, b: keys.tail(a).take(b-a)'),
    ('panic',12,'dst.len<1024','dst.len<1025'),
    ('schema',115,'if length>4294967295','if false'),
    ('reload',159,'160+6*%','160+5*%'),
    ('page',58,'0..<id.len','1..<id.len'),
    ('session',84,'return 18446744073709551615','return 0'),
    ('bytes',33,'if not gd_utf8(game)','if false'),
    ('canvas',7,'if x>0','if x>1'),
    ('bytes',5,'width>8','width>=8'),
]

def replay():
    root=Path(__file__).resolve().parents[1]
    out=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'web_reviewer'
    out.mkdir(parents=True,exist_ok=True)
    env=dict(os.environ,TMPDIR=str(out))
    env.pop('WEB_AUDIT_NATIVE',None)
    with tempfile.TemporaryDirectory(dir=out) as folder:
        scratch=Path(folder)
        for directory in ['oracle','vendor']:
            shutil.copytree(root/directory,scratch/directory)
        for f in [root/'sources.order',*root.glob('*.lsrk')]:
            shutil.copyfile(f,scratch/f.name)
        for index,(file,line,old,new) in enumerate(changes,1):
            ident=f'M{index:02}'
            name=file+'.lsrk'
            source=(root/name).read_text()
            lines=source.splitlines(keepends=True)
            assert lines[line-1].count(old)==1,ident
            lines[line-1]=lines[line-1].replace(old,new)
            (scratch/name).write_text(''.join(lines))
            result=subprocess.run([sys.executable,'-B','oracle/fault.py',name],
                                  cwd=scratch,env=env,capture_output=True,text=True,timeout=180)
            (scratch/name).write_text(source)
            log=result.stdout+result.stderr
            (out/(ident+'.log')).write_text(log)
            failed=re.findall(r'FAIL (test_\w+):',log)
            if index==3:
                assert result.returncode==0 and 'passed' in log, log[-500:]
                print(ident,'equivalent under the action line contract',flush=True)
            else:
                assert result.returncode and failed,(ident,log[-500:])
                print(ident,'rejected by',*failed,flush=True)

if __name__=='__main__':
    if not __debug__:
        raise RuntimeError("The comparisons require Python assertions")
    replay()
