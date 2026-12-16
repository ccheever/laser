"""Staged leaf builds use only reachable shared definitions."""
from pathlib import Path
import hashlib, json, os, re, shutil, subprocess
from link import prefix,import_records

here=Path(__file__).parent
group=here.parent
lower=group.parent
specs={'memo':(['base_float','cl_text'],'--owner ClEntryMemo'),
       'batches':(['cl_diag','cl_valid_diag','cl_same'],''),
       'capture':(['cl_text'],'--owner ClEntryCapture')}

def stage(work,tree,name):
    folder=work/name
    folder.mkdir()
    roots,options=specs[name]
    code=import_records(prefix(roots)).replace('@export_abi\npub fn base_','fn base_')
    if name=='batches':
        code+= (group/'refusals.lsrk').read_text().splitlines()[0]+'\n'
    if name=='capture':
        from link import subset
        code+=subset((group/'memo.lsrk').read_text(),['cl_entry_memo_copy'])
    (folder/'prefix').write_text(code+'\n')
    (folder/'options').write_text(options)
    for path in [lower/'types.lsrk',here/'trial.py',here/'constants.js',group/(name+'.lsrk')]:
        shutil.copyfile(path,folder/path.name)
    shutil.copyfile(here/(name+'_test.lsrk'),folder/'tests')
    shutil.copyfile(here/(name+'.rs'),folder/'driver.rs')
    src=tree/'contract/lower/src'
    stock=''
    if name=='memo':
        lib=(src/'lib.rs').read_text()
        stock='impl Ref {\n'+lib[lib.index('    fn fixed('):lib.index('    pub(crate) fn expr_code(')]+'}\n'
    if name=='batches':
        entry=(src/'entry.rs').read_text()
        errors=(src/'error.rs').read_text()
        stock='mod error { use super::LowerError; use std::collections::HashSet;\n'
        stock+=errors[errors.index('pub(crate) fn merge_refusals('):errors.index('#[cfg(test)]')]+'}\n'
        stock+=entry[entry.index('fn finish_lower_result('):entry.index('/// The output of compiling')]
        projection=(lower/'oracle/adapter/error.rs').read_text()
        stock+=projection[projection.index('pub(crate) fn pack('):projection.index('fn select(')]
    if name=='capture':
        cx=(src/'cx.rs').read_text()
        stock='impl LowerCx {\n'+cx[cx.index('    pub(crate) fn take_capture('):]
    (folder/'stock.rs').write_text(stock)
    return folder

def campaign(folder,name,initial,update):
    def sha(f):
        return hashlib.sha256(f.read_bytes()).hexdigest()
    inputs={p.name:sha(p) for p in sorted(folder.iterdir())}
    inputs['base']={str(p.relative_to(lower)):sha(p) for p in sorted((lower/'vendor/base').rglob('*.lsrk'))}
    file=name+'.lsrk'
    cmd='if [ -f "$LANE_ROOT/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B trial.py '+name
    args=['kmutate',file,'--root','.','--max','40','--jobs','2','--fast',cmd+' fast','--run',cmd+' full']
    stamp=dict(**initial,inputs=inputs,command=args)
    archive=here/(name+'_sweep.json')
    if archive.exists():
        saved=json.loads(archive.read_text())
        if saved['stamp']==stamp: return saved
    assert update, 'run ./check.sh sweep '+name
    out=folder.parent/(name+'.tsv')
    p=subprocess.run([*args,'--out',out],cwd=folder,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    print(p.stdout[-1400:],flush=True)
    assert out.exists() and p.returncode in (0,1)
    saved=dict(stamp=stamp,results={file:out.read_text().splitlines()})
    archive.write_text(json.dumps(saved,indent=2)+'\n')
    return saved

def check(work,tree,laser,run,initial,name,mode):
    folder=stage(work,tree,name)
    result={}
    if mode!='focused':
        data=campaign(folder,name,initial,mode=='sweep')
        from verify_sweep import verify
        result['campaign']=verify(dict(sha256=hashlib.sha256(json.dumps(data['stamp'],sort_keys=True).encode()).hexdigest(),
                                      results=data['results']),[name+'.lsrk'],data['stamp']['command'])
    if mode=='sweep': return result
    src=(folder/'prefix').read_text()+(folder/(name+'.lsrk')).read_text()
    (folder/'test.lsrk').write_text(src+'\n'+(folder/'tests').read_text())
    from parity_report import parity_report
    names=re.findall(r'^pub fn (test_cl_\w+)\(', (folder/'tests').read_text(),re.M)
    output=run(laser,'test','test.lsrk','--json',cwd=folder)
    print(parity_report(output,'test.lsrk',names),flush=True)
    assert json.loads(output)['ok'] and json.loads(output)['passed']==len(names)>0
    run('python3','-B','trial.py',name,'fast',cwd=folder)
    shutil.copyfile(lower/'types.lsrk',work/'types.lsrk')
    (work/(name+'.lsrk')).write_text(src)
    verified=run(laser,'verify',name+'.lsrk','--lean')
    passed,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verified).groups())
    result['lean']=dict(approved=passed,residual=total-passed)
    opts=(folder/'options').read_text().split()
    run(laser,'build',name+'.lsrk','--release','--lean',*opts,'--emit-abi',name+'_abi','--static-lib','lib'+name+'.a')
    shutil.copytree(work/(name+'_abi'),folder/'abi')
    count=4096 if mode=='focused' else 1_000_000
    if mode=='full' and name=='batches':
        from children import legacy
        summary=legacy(work,run,count)
        result['single_pool_comparisons']=count
    else:
        run('rustc','--edition=2024','-O','-C','panic=abort','driver.rs','-L',work,'-l','static='+name,'-o','driver',cwd=folder)
        summary=run('./driver',str(count),cwd=folder).strip()
    print(name,summary,flush=True)
    return dict(result,tests=len(names),wasm=len(names),generated=count,summary=summary,
                sha256=hashlib.sha256(src.encode()).hexdigest())
