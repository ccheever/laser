"""Exercise arena refusal without requiring the host to exhaust memory."""
from pathlib import Path
import os
import subprocess

fixture = '''
pub fn test_ce_snapshot_pair_refusal() -> bool:
	var s: CeSnapshotMount=CeSnapshotMount()
	if not s.begin(): return false
	if s.mount(node:0,leaf:0,tuple:0)!=1 or s.mount(node:1,leaf:0,tuple:0)!=2: return false
	if s.publish(identity:true,applied:false): return false
	return s.pair_count()==1 and s.resolve(node:1)==0 and s.reverse(view:1,strict:true)== -1
'''


def refuse_second(code):
    # The second static insert sees the same false returned by a full
    # arena. Do not modify the owner or the actual provider on disk.
    begin='return pairs.push(CeSnapshotPair(node:,view:))'
    assert code.count(begin)==1
    return code.replace(begin,'if node==2 and view==2: return false\n\t'+begin)+fixture


def exercise(work):
    src=work/'refused_pair.lsrk'
    code=refuse_second((work/'snapshot_mount.lsrk').read_text())
    guard='if not ce_snapshot_pair(edit pairs:,node:i+1,view:i+1): return false'
    assert code.count(guard)==1
    for omitted in [False,True]:
        src.write_text(code.replace(guard,guard.replace('return false','return true')) if omitted else code)
        cmd=[os.environ['LASER'],'test',str(src),'--native-timeout-ms','3600000']
        run=subprocess.run(cmd,capture_output=True,text=True)
        log=run.stdout+run.stderr
        if omitted:
            assert run.returncode==1 and 'FAIL test_ce_snapshot_pair_refusal' in log,log
        else:
            assert run.returncode==0 and '1/1 passed' in log,log
        print(log.strip()[:400],flush=True)
    return {'command':'laser test refused_pair.lsrk (normal and substituted publication result)',
            'refused':'publish on pair allocation failure'}
