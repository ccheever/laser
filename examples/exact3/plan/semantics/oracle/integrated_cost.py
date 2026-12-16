"""Paired end-to-end release timings in a successful check's scratch tree."""
import csv, json, os, shutil, subprocess, sys
from pathlib import Path

work=Path(sys.argv[1]).resolve()
assert json.loads((work/'evidence.json').read_text())['ok']
os.environ['SEM_LIB']=str(work)
program=Path(__file__).with_suffix('.rs').read_text()+(work/'sample.rs').read_text()

def build(arm):
    tree=work/arm
    (tree/'plan/examples/semantics_cost.rs').write_text(program)
    cmd=['cargo','build','--release','--offline','--locked','--message-format=json',
         '-p','exact-plan','--example','semantics_cost']
    output=subprocess.check_output(cmd,text=True,cwd=tree)
    binary,=[a['executable'] for a in map(json.loads,output.splitlines())
             if a.get('reason')=='compiler-artifact' and a['target']['name']=='semantics_cost']
    return shutil.copy2(binary,work/('cost_'+arm))

def measure(binary,case):
    proc=subprocess.Popen([binary,case],stdout=subprocess.PIPE)
    _,status,usage=os.wait4(proc.pid,0)
    proc.returncode=os.waitstatus_to_exitcode(status)
    assert proc.returncode==0,case
    rss=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
    return int(proc.stdout.read()),rss

arms=[build('stock'),build('overlay')]
out=csv.writer(sys.stdout,lineterminator='\n')
out.writerow(['case','round','first','stock_ns','k_ns','stock_peak_bytes','k_peak_bytes'])
for case in ('validate','redecode','design','design_owned','plan_edit'):
    for i in range(18):
        pair=[None,None]
        for k in [i%2,1-i%2]:
            pair[k]=measure(arms[k],case)
        if i>=3:
            (a,m),(b,n)=pair
            out.writerow([case,i-2,['stock','k'][i%2],a,b,m,n])
