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
        names={name.split("::")[-1] for name,state in row["overlay"]["tests"] if state=="ok"}
        row['additional']={}
        for target,args in [('queries',['--lib','--','--ignored','query_api::','--test-threads=1']),
                            ('layouts',['--test','save_layout','--','--ignored','shared::record_layouts'])]:
            extra=compare(cmd+args,os.environ,live,tier+'-'+target)
            row['additional'][target]=extra
            print(tier,target,extra['stock']['totals'],extra['overlay']['totals'],'matched',extra['matched'],flush=True)
            status|=extra['stock']['exit'] or extra['overlay']['exit'] or int(not extra['matched'])
            if extra['matched']:
                names.update(name.split("::")[-1] for name,state in extra["overlay"]["tests"] if state=="ok")
        if row["matched"]:
            row["files_with_all_cases"]={}
            for path in sorted((original/"game/physics/core/tests/shared").glob("*.rs")):
                code=path.read_text()
                cases=re.findall(r"#\[test\](?:(?!#\[test\]).)*?fn (\w+)\(",code,re.S)
                if cases and set(cases)<=names:
                    row["files_with_all_cases"][path.name]=cases
        Path('oracle/extended.json').write_text(json.dumps(report,indent=2)+'\n')
        status|=row['stock']['exit'] or row['overlay']['exit'] or int(not row['matched'])
    evidence["full_suites"]={dim:dict(command=report[dim]["command"],matched=report[dim]["matched"],
        additional=report[dim]["additional"],stock=report[dim]["stock"]["totals"],overlay=report[dim]["overlay"]["totals"],
        failed=[f[0] for f in report[dim]["overlay"]["failures"]],cases=report[dim].get("files_with_all_cases",{})) for dim in ("2d","3d")}
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    sys.exit(status)
if __name__=='__main__':main()
