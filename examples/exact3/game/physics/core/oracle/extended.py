"""Compare complete test outcomes. Preserve failures and both assertions verbatim."""
import json,os,re,subprocess,sys
from pathlib import Path
s=Path(os.environ['S'])
original=Path(os.environ['LANE_ROOT'])/'rust'
def summary(log):
    results=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
    outcomes=sorted(re.findall(r'^test (.+?) \.\.\. (ok|FAILED|ignored)',log,re.M))
    failures=re.findall(r"thread '([^']+)' (?:\(\d+\) )?panicked at ([^\n]+)\n(.+?)(?=\nnote:|\n\n)",log,re.S)
    return dict(totals=[sum(map(int,col)) for col in zip(*results)],tests=outcomes,failures=failures)
def compare(cmd,stock_env,live_env,tag):
    report=dict(command=cmd)
    for label,wd,env in [('stock',original,stock_env),('overlay',s/'overlay',live_env)]:
        r=subprocess.run(cmd,cwd=wd/'game',env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (s/f'{tag}-{label}.log').write_text(r.stdout)
        report[label]=dict(exit=r.returncode,**summary(r.stdout))
    a,b=report['stock'],report['overlay']
    report['matched']=a==b and bool(a['totals']) and a['totals'][1]==len(a['failures'])
    return report
def main():
    live=dict(os.environ)
    live['RUSTFLAGS']=live['RUSTDOCFLAGS']='-Ldependency='+str(s)+' --extern pc_bridge='+str(s/'libpc_bridge.rlib')
    live['CARGO_TARGET_DIR']=str(s/'integrated-target')
    evidence=json.loads(Path('evidence.json').read_text())
    report={'source_sha256':evidence['source_sha256'],'laser':evidence['laser'],'rust':evidence['rust']}
    status=0
    for tier in ['2d','3d']:
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-physics-'+tier]
        row=compare(cmd,os.environ,live,tier+'-all')
        print(tier,row['stock']['totals'],row['overlay']['totals'],'matched',row['matched'],flush=True)
        report[tier]=row
        Path('oracle/extended.json').write_text(json.dumps(report,indent=2)+'\n')
        status|=row['stock']['exit'] or row['overlay']['exit'] or int(not row['matched'])
    sys.exit(status)
if __name__=='__main__':main()
