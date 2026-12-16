"""One implementation and its dependencies. Never emits the coverage evidence."""
from pathlib import Path
import shutil, os, sys, subprocess, json
import new_sweep
import ordering

root=Path(os.environ['CARGO_TARGET_DIR'])/'forma-watch'
stage=root/('trial-'+sys.argv[1])
stage.mkdir(exist_ok=True)
def run(cmd,**kwargs):
    r=subprocess.run(cmd,cwd=stage,**kwargs)
    if r.returncode and r.stdout: print(r.stdout[:1400])
    r.check_returncode()
    return r

group=sys.argv[1]
_,full=new_sweep.stage(group,stage)
# Assemble with the same imports and declaration order as the mutation run.
stage_source=full.split(' && ')[0]
run(['bash','-c','source "$LANE_ROOT/lane-env.sh" && '+stage_source])
data=run([os.environ['LASER'],'test','trial.lsrk','--json','--native-timeout-ms','3600000'],stdout=subprocess.PIPE).stdout; result=json.loads(data)
assert result['ok'] and [e['status'] for e in result['entries']]==['complete']
print(group,result['passed'],'passed')
code=(stage/'trial.lsrk').read_text().split('pub fn test_cli_')[0]
(stage/'watch.lsrk').write_text(code)
run([os.environ['LASER'],'build','watch.lsrk','--lean','--release','--static-lib','libwatch.a','--emit-abi','abi'])
if group=='keybytes':
    shutil.copy('oracle/adapter/retention.rs',stage/'adapter.rs')
    shutil.copy(root/'value.rs',stage)
    (stage/'retention.rs').write_text(Path('oracle/retention.rs').read_text().replace('1_000_000','4096'))
    run(['rustc','--edition=2021','-O','retention.rs','-L','.','-l','static=watch'])
    assert run(['./retention'],stdout=subprocess.PIPE,text=True).stdout==Path('oracle/retention.tsv').read_text()
else:
    shutil.copy('oracle/adapter/pool.rs',stage)
    if group=="ordering":shutil.copy("oracle/order_adapter.rs",stage)
    if group=='session':
        import probes
        shutil.copy(root/'checker_body.rs',stage)
        probes.stage(stage)
shutil.copy('oracle/'+group+'.rs',stage)
run(['rustc','--edition=2021','--cfg','test','-O',group+'.rs','-L','.','-l','static=watch'])
run(['./'+group,'4096'])
