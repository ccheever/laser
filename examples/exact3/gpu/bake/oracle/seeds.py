from pathlib import Path
import json,os,subprocess
s=Path(os.environ['S'])
source=(s/'replay.lsrk').read_text()
for old,new in [('v2025.1 ', 'v2025.2 '),('space254);','space253);'),('dst[6+i]=512+samplers','dst[6+i]=513+samplers'),('if v[9]!=0: return 2','if v[9]!=0: return 11'),('if order==0: duplicate=true','if order==0: duplicate=false'),('n: text.len, mode: 1','n: text.len, mode: 0'),('if op==6: next=5','if op==6: next=6'),('b"-mmacosx-version-min=13.0"','b"-mmacosx-version-min=14.0"'),('one=fresh','one=uint'),('one=b','one=a'),('ranges[p]=used-(next-start)','ranges[p]=used'),('if job[2]!=0: next=6','if job[2]!=0: next=5')]:
    assert source.count(old)==1
    path=s/'seed.lsrk'
    path.write_text(source.replace(old,new))
    run=subprocess.run([os.environ['LASER'],'test',str(path),'--json'],text=True,stdout=subprocess.PIPE)
    report=json.loads(run.stdout)
    assert run.returncode==1 and report['failed'] and not report['entry_errors'],report
    print(old+' -> '+new)
