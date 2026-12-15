"""One child per measurement. Compare all output after the timed interval."""
import json
import os
from pathlib import Path
import subprocess
import sys


def scale(run,work,env,libs,sizes):
    flags=['rustc','--edition=2021','-O','-Cpanic=abort']
    adapter=work/'libscale_web.rlib'
    run(*flags,'--crate-type=rlib','--crate-name=scale_web','oracle/adapter/lib.rs',
        *libs,'-o',adapter,env=dict(env,BINDINGS=str(work/'webmotion.rs')))
    ref=next(x.split('=',1)[1] for x in libs if x.startswith('exact_web_motion='))
    def measure(name,n):
        output=work/('scale-'+name+'.bin')
        with output.open('wb') as out, (work/'time.txt').open('w') as err:
            child=subprocess.Popen([work/('nodes-'+name),str(n)],stdout=out,stderr=err)
            _,status,usage=os.wait4(child.pid,0)
            child.returncode=os.waitstatus_to_exitcode(status)
        log=(work/'time.txt').read_text()
        assert child.returncode==0,log
        insert,total=map(int,log.split())
        return dict(insert_ns=insert,through_lower_ns=total,
                    peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
    for name,lib in [('rust',ref),('k',adapter)]:
        run(*flags,'oracle/scale.rs',*libs,'--extern','web='+str(lib),'-Lnative='+str(work),
            '-lstatic=wm','-o',work/('nodes-'+name))
    rows=[]
    for n in sizes:
        row={'nodes':n}
        for name in ['rust','k']:
            row[name]=measure(name,n)
        assert (work/'scale-rust.bin').read_bytes()==(work/'scale-k.bin').read_bytes()
        print('Node growth',row,flush=True)
        rows.append(row)
    (work/'scale.json').write_text(json.dumps(rows,indent=2)+'\n')
    return rows
