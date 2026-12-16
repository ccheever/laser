"""Build the stateful owners in isolation, including in a kmutate checkout."""
import json, os, subprocess, sys, tempfile
from pathlib import Path

def build(run,work,name,count):
    source=Path('native',name+'.lsrk')
    owner='Android'+name.capitalize()
    abi=work/(name+'abi')
    run(os.environ['LASER'],'build',source,'--owner',owner,'--release','--lean',
        '--emit-abi',abi,'--static-lib',work/('lib'+name+'.a'))
    os.environ['ANDROID_'+name.upper()]=str(abi/(name+'.rs'))
    exe=work/('check_'+name)
    run('rustc','--edition=2021','-O','oracle/'+name+'.rs','-L',work,'-lstatic='+name,'-o',exe)
    return json.loads(run(exe,str(count)))

if __name__=='__main__':
    with tempfile.TemporaryDirectory() as folder:
        print(build(lambda *cmd:subprocess.check_output(cmd,text=True,timeout=90),
                    Path(folder),sys.argv[1],2048))
