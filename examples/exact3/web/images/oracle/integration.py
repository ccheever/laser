from pathlib import Path
import collections,os,re,subprocess,sys,shlex,shutil
from tree import tree

def prepare(work,run):
    root=tree(work)
    build=root/'web/build.rs'
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("IMAGE_WORK"));
    println!("cargo:rerun-if-changed={}/libimage_k.rlib", env!("IMAGE_WORK"));'''))
    run('rustc','--crate-name','image_k','--edition=2021','--crate-type=rlib','-O',
        work/'webimages.rs','-L','native='+str(work),'-lstatic=webimages','-o',work/'libimage_k.rlib')
    src=root/'web/src'
    lib=src/'lib.rs'
    def read(name):return Path('oracle/adapter',name+'.rs').read_text()
    lib.write_text(lib.read_text()+'\n'+read('host'))
    for name in ['img_dims','media']:
        path=src/(name+'.rs')
        original=path.read_text()
        tests=original[original.index('#[cfg(test)]'):]
        path.write_text(read(name)+'\n'+tests)
    asset=src/'assets.rs'
    original=asset.read_text()
    def part(a,b): return original[original.index(a):original.index(b)]
    body=original[:original.index('impl Stamp')]+part('#[derive(Clone)]\npub(crate) struct Fingerprint','impl Fingerprint')
    body+=part('pub(crate) type Cache','/// Content-hashed immutable path')
    body+=read('collect')+'\n'+read('paths')+'\n'
    body+=read('plan')+read('walk')
    body=body.replace('use exact_kernel_style::PropId;', '').replace('instructions, MAX_VALUE_DEPTH','instructions').replace('ActionsId, ArmsId, BindingKind,','ArmsId,').replace('Opcode, RegionKind,','Opcode,')
    asset.write_text(body+'\n'+original[original.index('#[test]\nfn conditional_photos'):])
    return root

def run_suites(work,run,stage,clean,full):
    root=prepare(work,run)
    env=dict(os.environ,IMAGE_WORK=str(work),NODE_OPTIONS='--require='+str(Path('../oracle/tempdir.cjs').resolve()))
    runner=[sys.executable,'-B','../oracle/offline.py'] if sys.platform.startswith('linux') else []
    cmd=runner+['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(root/'Cargo.toml'),'-p']
    target='exact-static-web'
    runs=[('unit',[target,'--lib','--','--include-ignored','--skip','export_site_for_browser_test','img_dims::','media::tests::','image_hint_tests::','assets::conditional_photos']),
          ('root-assets',[target,'--test','root-assets'])]
    if full: runs.extend([('exact-session-web',['exact-session-web']),(target,[target])])
    failures=[]
    for name,args in runs:
        trace=work/(name+'.calls')
        trace.write_text('')
        label=clean(shlex.join(cmd+args))
        print(label,flush=True)
        stage['commands'].append(label)
        log=work/(name+'.log')
        with log.open('w') as stream:
            result=subprocess.run(cmd+args,stdout=stream,stderr=subprocess.STDOUT,env=dict(env,IMAGE_TRACE=str(trace)))
        output=log.read_text(errors='replace')
        summaries=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',output)
        counts=[sum(map(int,col)) for col in zip(*summaries)]
        calls=collections.Counter(trace.read_text().splitlines())
        stage[name]=dict(zip(['passed','failed','ignored'],counts),exit=result.returncode,calls=sum(calls.values()))
        print(name,stage[name],flush=True)
        if name in ('unit','root-assets'): stage[name]['observed']=dict(sorted(calls.items()))
        if result.returncode or not counts or not counts[0] or not calls:
            failures.append(name)
            print(output[-1600:],flush=True)
            parts=re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',output)
            parts=[p for p in parts if 'test result: FAILED' in p or 'error:' in p]
            text=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',''.join(parts) or output)
            dst=Path('oracle/failures',name+'.txt')
            dst.parent.mkdir(exist_ok=True)
            dst.write_text(clean(text))
        if not counts: break
    stage['failed_suites']=failures
    if failures: raise RuntimeError('Integration failures '+str(failures))
