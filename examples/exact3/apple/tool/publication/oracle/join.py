"""Invoke the lead's provider join from the tool directory, entirely in scratch."""
import json,sys
from pathlib import Path
sys.path.insert(0,str(Path('oracle').resolve()))
import combined

groups=[r['group'] for r in combined.manifest() if list(combined.sources(r['group']))]
assert {'symbols','selection','admission','prebuilt','publication'} <= set(groups)
summary=combined.build(groups)

def handoff():
    import subprocess
    folder=combined.WORK/'joined'
    driver=Path('publication/oracle/handoff.rs')
    (folder/'handoff.rs').write_bytes(driver.read_bytes())
    cmd=['rustc','--edition=2021','--test','handoff.rs','-L','.','-lstatic=at','-o','handoff']
    subprocess.run(cmd,cwd=folder,check=True)
    report=subprocess.check_output(['./handoff'],cwd=folder,text=True)
    assert '3 passed; 0 failed' in report
    print(report)
    return dict(command=' '.join(cmd)+' && ./handoff',passed=3)

summary['handoff']=handoff()
(combined.WORK/'join.json').write_text(json.dumps(summary,indent=2))
