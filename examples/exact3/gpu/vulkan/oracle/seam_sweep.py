"""Replay only the shared modules whose source or test inputs changed."""
from pathlib import Path
import csv,hashlib,json,os,shutil,subprocess,sys
root=Path(__file__).resolve().parents[1]
base=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'vulkan_seam_faults'
def campaign(name):
    report=root/('adapter/'+name+'-sweep.json' if name in ('runtime','submit','rules','lifetime','probe','audit','model','note','device','instance','bootstrap') else 'shared/sweeps.json')
    result=json.loads(report.read_text()) if report.exists() else {}
    folder=base/name
    work=folder/'unit'
    if work.exists():shutil.rmtree(work)
    work.mkdir(parents=True)
    shutil.copyfile(root/'shared.lsrk',work/'shared.lsrk')
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    if name in ('submit','rules','lifetime','probe','audit','model','note','device','instance','bootstrap'):
        if name in ('audit','note'):shutil.copyfile(base.parent/('vulkan_'+name)/'prefix',work/'prefix')
        if name=='probe':shutil.copyfile(root/'shared/adapter.lsrk',work/'adapter.lsrk')
        if name=='lifetime':shutil.copyfile(root/'shared/context.lsrk',work/'context.lsrk')
        shutil.copyfile(root/'adapter'/(name+'.lsrk'),work/(name+'.lsrk'))
        shutil.copyfile(base.parent/('vulkan_'+name)/'tests',work/'tests')
        shutil.copyfile(root/'oracle/wasm.cjs',work/'wasm.cjs')
        inputs='prefix ' if name in ('audit','note') else ''
        command+=f'cat {inputs}{name}.lsrk tests > replay.lsrk && "$LASER" build replay.lsrk --target=wasm32 --dev --lean && node wasm.cjs replay.wasm'
    elif name=='runtime':
        for f in ('adapter/runtime.lsrk','shared/provider.lsrk','oracle/wasm.cjs'):
            shutil.copyfile(root/f,work/Path(f).name)
        for f in ('prefix','tests'):
            shutil.copyfile(base.parent/'vulkan_runtime'/f,work/f)
        command+='(head -1 runtime.lsrk && cat prefix && tail -n +2 runtime.lsrk && cat tests) > replay.lsrk && "$LASER" build replay.lsrk --target=wasm32 --dev --lean && node wasm.cjs replay.wasm'
    elif name=='reason':
        for f in ('adapter/reason.lsrk','shared/native_result.lsrk','adapter/oracle/native-vectors','adapter/oracle/render.cjs'):
            shutil.copyfile(root/f,work/Path(f).name)
        shutil.copyfile(base.parent/'vulkan_result/prefix',work/'prefix')
        command+='cat prefix reason.lsrk > render.lsrk && "$LASER" build render.lsrk --target=wasm32 --dev --lean && node render.cjs render.wasm native-vectors'
    else:
        for f in [name+'.lsrk',name+'_tests.lsrk']:
            shutil.copyfile(root/'shared'/f,work/f)
        shutil.copyfile(root/'oracle/wasm.cjs',work/'wasm.cjs')
        command+=f'"$LASER" build {name}_tests.lsrk --target=wasm32 --dev --lean && node wasm.cjs {name}_tests.wasm'
    key=hashlib.sha256()
    for p in sorted(work.iterdir()):key.update(hashlib.sha256(p.read_bytes()).digest())
    stamp=key.hexdigest()
    if result.get(name,{}).get('inputs_sha256')==stamp:return
    table=folder/'mutants.tsv'
    args=['kmutate',name+'.lsrk','--root','.','--jobs','2','--max','40','--seed','1','--timeout','60','--run',command,'--out','../mutants.tsv']
    if not (folder/'stamp').exists() or (folder/'stamp').read_text()!=stamp or not table.exists():
        table.unlink(missing_ok=True)
        r=subprocess.run(args,cwd=work,capture_output=True,text=True)
        (folder/'sweep.log').write_text(r.stdout+r.stderr)
        if r.returncode not in (0,1) or not table.exists():sys.exit((r.stdout+r.stderr)[-1200:])
        (folder/'stamp').write_text(stamp)
    rows=list(csv.DictReader(table.open(),delimiter='\t'))
    bad=[(r['line'],r['was'],r['became'],r['result'],r['source']) for r in rows if r['result']!='refused']
    allowed=report.parent/'mutation-survivors.tsv'
    accepted=[]
    if allowed.exists():
        for r in csv.DictReader(allowed.open(),delimiter='\t'):
            if r['file']==name+'.lsrk' and r['reason'].strip():accepted.append((r['line'],r['was'],r['became'],'SURVIVED',r['source']))
    if not rows or sorted(accepted)!=sorted(bad):
        print(name, 'unresolved',bad,flush=True)
        return False
    result[name]=dict(compiler=os.environ['K_PIN'],inputs_sha256=stamp,command=args,seeded=len(rows),refused=len(rows)-len(bad),equivalent=bad)
    report.write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
    print('sweep',name,len(rows)-len(bad),len(rows),flush=True)
    return True
if __name__=='__main__':
    failures=[n for n in sys.argv[1:] if campaign(n) is False]
    if failures:sys.exit('unresolved mutations in '+', '.join(failures))
