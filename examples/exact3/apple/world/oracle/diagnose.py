"""Optional macOS stock-only scheduling trace. Excluded from parity results."""
import os,sys,subprocess,re,json
from artifacts import report as artifact
from pathlib import Path
import check as c

def diagnose():
    assert sys.platform=='darwin'
    tree=c.tree('diagnose')
    src=Path(os.environ['RUST_TREE'])
    test=Path('apple/world/tests/d33_and_m3_m4.rs')
    assert (src/test).read_bytes()==(tree/test).read_bytes()
    file=Path('game/mount/src/lib.rs')
    s=(src/file).read_text()
    start='        self.updates(asking && !self.lost)?;'
    end='        if matches!(result, Wait::Rest) && asking {'
    assert s.count(start)==s.count(end)==1
    s=s.replace(start,start+'''
        eprintln!("AWSTEP hidden={} active={} asking={} full={} lost={} deadline={}",
            self.hidden,self.active,asking,self.ledger.full(),self.lost,deadline.is_some());''')
    s=s.replace(end,'''        eprintln!("AWSTEP return={}", match &result {
            Wait::Update{..}=>"update", Wait::Rest=>"rest", Wait::Wake=>"wake", Wait::Deadline=>"deadline",
        });
'''+end)
    assert (tree/file).resolve().is_relative_to(tree) and not (tree/file).samefile(src/file)
    (tree/file).write_text(s)
    target='m3_m4_rendered_world_rests_when_hidden_and_recovers_after_suspend'
    cmd=['cargo','test','--offline','--locked','-p','exact-apple-world','--test','d33_and_m3_m4',target,
         '--','--exact','--nocapture','--test-threads=1']
    proc=subprocess.run(cmd,cwd=tree/'game',capture_output=True,text=True)
    log=proc.stdout+proc.stderr
    (c.work/'diagnose.log').write_text(log)
    rows=re.findall(r'AWSTEP ([^\n]+)',log)
    before=re.findall(r'AWSTEP ([^\n]+)',log.split('panicked at',1)[0])
    if not rows: raise RuntimeError(log[-1500:])
    report=dict(rust_pin=os.environ['EXACT3_PIN'],command=cmd,stock_with_logging=True,
        passed=proc.returncode==0,observations=len(rows),before_assertion=len(before),last=before[-24:],
        diagnostic=[line for line in log.splitlines() if line.startswith(('M3:', 'M4:'))])
    artifact('diagnose.json').write_text(json.dumps(report,indent=2)+'\n')
    print(report)
    return proc.returncode

if __name__=='__main__': raise SystemExit(diagnose())
