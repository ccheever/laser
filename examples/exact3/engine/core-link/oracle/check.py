"""Run from the port root. All generated code and build state stay under the target."""
import json, os, platform, re, shlex, subprocess, sys
from pathlib import Path

root = Path.cwd()
env = os.environ
work = Path(env["TMPDIR"]).resolve()
rust = Path(env.get("RUST_TREE",work/"absent")).resolve()
laser = env["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
if mode=='replay':
    work=work/'replay'
    work.mkdir(exist_ok=True)
evidence = dict(host=platform.platform(), compiler=env.get("K_PIN") or env["LASER_PIN"],
                exact3=env.get("EXACT3_PIN"), rungs={"1":[],"2":[],"3":[]})
def run(rung,*cmd,cwd=work,negative=False,**meta):
    opts = env.copy()
    if sys.platform=="darwin" and cmd[:2]==(laser,"test"):
        opts["CCC_OVERRIDE_OPTIONS"]="x-fuse-ld=lld"
        meta["CCC_OVERRIDE_OPTIONS"]=opts["CCC_OVERRIDE_OPTIONS"]
    command=shlex.join(list(map(str,cmd)))
    for label,path in [('WORK',work),('RUST_TREE',rust),('PORT',root),('LASER',laser)]:
        command=command.replace(str(path),'$'+label)
    print(command,flush=True)
    result=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,env=opts)
    s=result.stdout
    rec=dict(command=command,exit=result.returncode,**meta)
    if rung: evidence["rungs"][str(rung)].append(rec)
    m=re.search(r'(\d+)/(\d+) (?:CheckIr sites approved by Lean|sites Lean-certified)',s)
    if not m: m=re.search(r'LEAN (\d+)/(\d+)',s)
    if m: rec.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    m=re.search(r'(\d+)/(\d+) passed',s)
    if m: rec.update(passed=int(m[1]),total=int(m[2]))
    if negative:
        rec['refused']=bool(result.returncode and m and int(m[1])<int(m[2]))
    if (not rec['refused'] if negative else result.returncode!=0):
        rec['error']=s[-3500:]
        print(s[-3500:])
        raise RuntimeError(command)
    return s

def rust_build():
    log=run(2,'cargo','build','--offline','--locked','--lib','-p','exact-core-link','-p','contract','--message-format=json',cwd=rust)
    dirs=set()
    libs={}
    for line in log.splitlines():
        if not line.startswith('{'): continue
        item=json.loads(line)
        for path in item.get('filenames',[]):
            if path.endswith(('.rlib','.dylib','.so')):
                dirs.add(Path(path).parent)
                libs[item['target']['name']]=path
    args=['-Ldependency='+str(p) for p in sorted(dirs)]
    for name in ['contract','exact_plan','exact_core_link','exact_core_plan','exact_kernel_style','serde_json']:
        args.append('--extern='+name+'='+libs[name])
    # Private functions have no public caller exposing their intermediate
    # results. Append accessors in a separate copy, leaving all bodies intact.
    import shutil
    copy=work/'probes'
    shutil.copytree(rust/'engine/core-link/src',copy,dirs_exist_ok=True)
    for name,accessor in {
        'grid':'pub fn canonical(s:&str)->Option<Vec<Track>>{let mut v=vec![];lower(s,&mut v,&mut false)?;Some(v)}',
        'box_values':'pub(crate) fn oracle_units(n:f32,s:f64)->Option<i32>{units(n,s)}',
        'style':'pub(crate) use box_values::oracle_units; pub(crate) fn oracle_placement(s:&str)->Option<[u32;2]>{pack_grid_placement(s)}',
        'lib':'pub fn units(n:f32,s:f64)->Option<i32>{style::oracle_units(n,s)} pub fn placement(s:&str)->Option<[u32;2]>{style::oracle_placement(s)} pub use grid::{tracks,canonical}; pub fn format_op(op:exact_core_layout::math::MathOp)->String{style::math::format_op(op)} pub fn reads_env(ops:&[exact_core_layout::math::MathOp])->bool{style::math::reads_env(ops)} pub fn combine(kind:u32,size:usize,fixed:u16)->(Option<u16>,Vec<exact_core_layout::math::MathOp>){use style::math::Combine::*;let mut ops=vec![exact_core_layout::math::MathOp::Auto;size];let root=[Sum,Min,Max][kind as usize].apply(&mut ops,fixed);(root,ops.split_off(size))}'
    }.items():
        with (copy/(name+'.rs')).open('a') as f: print('\n'+accessor,file=f)
    crates='exact_core exact_core_fetch exact_core_layout exact_core_eval exact_core_plan exact_kernel_style exact_motion exact_num exact_plan exact_scene serde_json'.split()
    flags=['-Ldependency='+str(p) for p in sorted(dirs)]
    flags.extend('--extern='+name+'='+libs[name] for name in crates)
    (work/'benchdeps').write_text('\n'.join(flags)+'\n')
    run(2,'rustc','--edition=2021','@benchdeps','--crate-type=rlib','--crate-name=probes','probes/lib.rs','-o','libprobes.rlib')
    args+=['--extern=probes=libprobes.rlib','--extern=exact_core_layout='+libs['exact_core_layout']]
    (work/'deps').write_text('\n'.join(args)+'\n')
    run(2,'rustc','--edition=2021','@deps',rust/'engine/core-link/src/bin/exact-core-link.rs','-o','stock')
    run(2,'rustc','--edition=2021','@deps',root/'oracle/harvest.rs','-o','harvest')
    if mode=='bench':
        (work/'plans').mkdir(exist_ok=True)
        env['CL_PLANS']=str(work/'plans')
    data=run(2,'./harvest')
    if mode=='bench':
        crates='exact_core exact_core_fetch exact_core_layout exact_core_eval exact_core_plan exact_kernel_style exact_motion exact_num exact_plan exact_scene serde_json'.split()
        flags=['-Ldependency='+str(p) for p in sorted(dirs)]
        flags.extend('--extern='+name+'='+libs[name] for name in crates)
        (work/'benchdeps').write_text('\n'.join(flags)+'\n')
        env['CL_ABI']=str(work/'abi')
        run(0,'rustc','--edition=2021','-O','@benchdeps','--crate-name=exact_core_link','--crate-type=rlib',rust/'engine/core-link/src/lib.rs','-o','libreference.rlib')
        run(0,'rustc','--edition=2021','-O','@benchdeps','--extern=exact_core_link=libreference.rlib','-Lnative=abi','-lstatic=cl',root/'oracle/bench.rs','-o','bench')
        raw=run(0,'./bench',*sorted((work/'plans').glob('*.contract')))
        print(raw)
        (root/'bench.csv').write_text(raw)
        return
    from capture import capture
    data+=capture(root,rust,work,run,evidence)
    fixture=root/'oracle/vectors.jsonl'
    if mode=='record': fixture.write_text(data)
    if data!=fixture.read_text(): raise ValueError('reference differs from committed vectors')

from replay import replay

def main():
    from providers import provider
    src=''
    for name in (root/'join.txt').read_text().splitlines():
        path=root/name
        contents=provider(path) if name.startswith('vendor/engine/core-eval/') or name.endswith('/motion.lsrk') else path.read_text()
        src+='\n'.join(line for line in contents.splitlines() if not line.startswith('from '))+'\n'
    if mode!='replay':
        (work/'cl.lsrk').write_text(src)
        run(1,laser,'build','cl.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libcl.a')
        if mode=='build':
            run(1,laser,'build','cl.lsrk','--release','--lean','--target=wasm32','-o','cl.wasm')
            return
        evidence['rustc']=run(0,'rustc','--version').strip()
        assert evidence['exact3']
        if mode=='integration':
            rust_build()
            from adapter.overlay import integrate
            integrate(root,rust,work,run,evidence)
            print(evidence['rungs']['3'])
            return
        rust_build()
        if mode=='bench': return
    only=sys.argv[2] if mode=='replay' and len(sys.argv)>2 else None
    tests,count=replay(root,only)
    if only:
        from subset import subset
        src=subset(src,tests)
    (work/'suite.lsrk').write_text(src+'\n'+tests)
    run(2,laser,'test','suite.lsrk',vectors=count)
    if mode=='replay': return
    run(1,laser,'build','suite.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg=-zstack-size=131072','-o','suite.wasm')
    run(2,'node',root/'oracle/wasm.js','suite.wasm',str(count))
    bad=src.replace('kinds[i]==2','kinds[i]==3',1)
    assert src!=bad
    (work/'fault.lsrk').write_text(bad+'\n'+tests)
    run(2,laser,'test','fault.lsrk',negative=True,mutation="image kind 2 to 3")
    print(count,'vectors')
try:
    main()
    evidence['passed']=True
finally:
    if mode in ('record','check'):
        (root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
