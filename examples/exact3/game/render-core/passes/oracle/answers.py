"""Force a distinct successful answer after the K call, once per native export."""
from pathlib import Path
import os
import re
import subprocess

def verify(work,game,group):
    entries=set()
    for path in group.glob('*.lsrk'):
        entries.update(re.findall(r'@export_abi\npub fn (rc_\w+)',path.read_text()))
    binding=(work/'joined-abi/joined.rs').read_text()
    def inject(m):
        name=m[2]
        if name not in entries:
            return m[0]
        change={'bool':'out_ret=!out_ret;', 'RcBatch':'out_ret.geometry^=1;', 'RcClearRequest':'out_ret.index^=1;', 'RcPassHooks':'out_ret.post^=1;'}.get(m[3],'out_ret^=1;')
        return m[0]+f'    if std::env::var("RC_SENTINEL").as_deref()==Ok("{name}") {{ {change} }}\n'
    pattern=r'^(pub fn (rc_\w+)\([^\n]+\) -> Result<(\w+), LaserError> \{\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;\n)'
    (work/'answers-binding.rs').write_text(re.sub(pattern,inject,binding,flags=re.M))
    env=dict(os.environ,OUT_DIR=str(work))
    exe=work/'answers'
    subprocess.run(['rustc','--edition=2021','-O',group/'oracle/answers.rs','-Lnative='+str(work),
                    '-lstatic=joined','-o',exe],cwd=game,env=env,check=True,stderr=(work/'answers.log').open('w'))
    subprocess.run([exe],env=env,check=True)
    refused=[]
    for name in sorted(entries):
        env['RC_SENTINEL']=name
        subprocess.run([exe],env=env,check=True)
        proc=subprocess.run([exe],env=dict(env,RC_ORIGINAL='1'),text=True,stderr=subprocess.PIPE)
        assert proc.returncode and 'lost native result '+name in proc.stderr,name
        refused.append(name)
    print('Rejected original answers after successful calls',len(refused))
    return dict(command='rustc --edition=2021 -O oracle/answers.rs -Lnative=$work -lstatic=joined',
                refused=refused)
