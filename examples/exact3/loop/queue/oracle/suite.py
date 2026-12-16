import os, re, shutil, json, subprocess
from pathlib import Path
from check import root, work, tree, run, overlay, files, laser, commands

base = work/'build'
policy = root.parent/'policy'
targets = {
    'lib':['--lib','queue::','--','--test-threads=1','--skip','queue::tests::growth::','--skip','queue::owner_coverage::'],
    'cli':['--test','queue_receipts','--','--test-threads=1']
}
cargo = ['cargo','test','-p','exact-loop','--locked','--offline']

def build_policy():
    # Stage the published policy order exactly as policy/oracle/check.py.
    dest=work/'policy'
    dest.mkdir(exist_ok=True)
    shutil.copy(root.parent/'types.lsrk',dest)
    src='\n'.join((policy/n).read_text() for n in (policy/'order').read_text().splitlines())
    modules=['base/fields','base/number','base/text','toml/reader','toml/position','toml/diagnostic','toml/render','toml/projection']
    joined='\n'.join(line for m in modules for line in (policy/'vendor'/(m+'.lsrk')).read_text().splitlines() if not line.startswith('from "'))
    (dest/'base.lsrk').write_text(joined+'\n')
    names=re.findall(r'^from "(?!types).*?" import (.+)',src,re.M)
    src='from "base.lsrk" import '+', '.join(names)+'\n'+re.sub(r'^from "(?!types).*?\n','',src,flags=re.M)
    (dest/'policy.lsrk').write_text(src)
    r=json.loads(run([laser,'build','policy.lsrk','--release','--lean','--json','--symbol-prefix','qpolicy_','--emit-abi','abi','--static-lib','libpolicy.a'],dest))
    assert r['ok'] and r['verification_mode']=='lean4'
    return dict(approved=r['lean_approved'], residual=r['lean_total']-r['lean_approved'])

def install():
    dest=work/'adapter'
    lib=overlay(dest)
    path=lib/'src/queue.rs'
    src=path.read_text()
    header=src[:src.index('fn run(')]
    tail=src[src.index('#[cfg(test)]\nmod tests;'):]
    adapter='\n'.join((root/'oracle/adapter'/f).read_text() for f in ['bridge.rs','run.rs'])
    from controls import instrument
    instrument(lib,base)
    adapter=adapter.replace('include!(concat!(env!("QUEUE_BUILD"), "/abi/queue.rs"));','include!("queue_bindings.rs");')
    assert 'queue_bindings' in adapter
    path.write_text(header+adapter+'\n'+tail)
    shutil.copy(policy/'oracle/adapter/owners.rs',lib/'src/owners.rs')
    pieces=lib/'src/pieces.rs'
    src=pieces.read_text()
    pieces.write_text(src[src.index('pub(crate) const REPLAY:'):src.index('pub(crate) fn replay_bounds')]+(policy/'oracle/adapter/pieces.rs').read_text())
    build=lib/'build.rs'
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
    for (path,name) in [(env!("QUEUE_BUILD"),"queue"),(env!("POLICY_BUILD"),"policy")] {
        println!("cargo:rustc-link-search=native={path}");
        println!("cargo:rustc-link-lib=static={name}");
        println!("cargo:rustc-link-arg-bins={path}/lib{name}.a");
        println!("cargo:rerun-if-changed={path}/lib{name}.a");
    }'''))
    for f in files: assert (tree/f).read_bytes()==(dest/f).read_bytes()
    import returns
    returns.install(lib,(tree/"loop/src/queue.rs").read_text())
    return dest

def suite(mode):
    dest=install() if mode=='adapter' else tree
    env=dict(os.environ,QUEUE_BUILD=str(base),POLICY_BUILD=str(work/'policy'))
    if mode=='adapter':
        env['CARGO_TARGET_DIR']=str(work/'linked')
        (base/'policy_hits').write_text('')
        env['LO_POLICY_TRACE']=str(base/'policy_hits')
    if mode=='observe':
        dest=work/'observe'
        lib=overlay(dest)
        src=lib/'src/queue.rs'
        src.write_text(src.read_text().replace('fn run(', 'fn stock_run(').replace('fn verify_gate(', 'fn stock_verify_gate(')+'\n'+Path('oracle/observe.rs').read_text())
        env.update(QUEUE_OBSERVE=str(dest), CARGO_TARGET_DIR=str(work/'observed'))
        for name in ['runs','gates']: (dest/name).write_text('')
    report={}
    for key,flags in targets.items():
        cmd=cargo+flags
        commands.append(mode+' '+' '.join(cmd))
        log=work/(mode+'-'+key+'.log')
        with log.open('w') as fp:
            p=subprocess.run(cmd,cwd=dest,env=env,stdout=fp,stderr=subprocess.STDOUT)
        if mode=='observe' and key=='lib':
            for name in ['runs','gates']:
                shutil.copy(dest/name,dest/('lib-'+name))
        data=log.read_text()
        cases=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)',data,re.M))
        expected=set()
        for file in files:
            if (key=='lib')!=file.startswith('loop/src'): continue
            expected.update(re.findall(r'^#\[test\]\s*fn (\w+)',(tree/file).read_text(),re.M))
        if {c.split('::')[-1] for c in cases}!=expected:
            raise RuntimeError(data[-3500:])
        failures=sorted(n for n,v in cases.items() if v=='FAILED')
        assert (p.returncode==0)==(not failures)
        report[key]=dict(exit=p.returncode,passed=len(cases)-len(failures),failed=failures)
        print(mode,key,len(cases)-len(failures),'passed',len(failures),'failed',flush=True)
    return report

if __name__=='__main__':
    print(build_policy(),flush=True)
    print(suite('adapter'))

def audit():
    from controls import controls
    result={'policy':build_policy()}
    for mode in ['stock','observe','adapter']:
        result[mode]=suite(mode)
        if mode=='observe':
            if 'harvest' in os.sys.argv:
                for name in ['runs','gates']:
                    shutil.copy(work/'observe'/name,root/'oracle'/(name+'.jsonl'))
            result['observations']={name:len((work/'observe'/name).read_text().splitlines()) for name in ['runs','gates']}
    for mode in ['observe','adapter']:
        assert result[mode]==result['stock'],(mode,result)
    lib=set(re.findall(r'^test (queue::\S+) \.\.\. (?:ok|FAILED)',(work/'adapter-lib.log').read_text(),re.M))
    hits={name:set(x.split(' ')[0] for x in (base/name).read_text().splitlines()) & lib for name in ['entered','policy_hits']}
    result['library_calls']=dict(queue=len(hits['entered']),policy=len(hits['policy_hits']),neither=sorted(lib-hits['entered']-hits['policy_hits']))
    result['disabled']=controls(work,root)
    commands.append('per entry: adapter test binary --exact CASE with a disabled queue binding')
    result['unmodified_tests']=files
    result['claimed']=False
    result['reason']='No dependent crate. Gate callback still runs the reference. See the stock failures.'
    return result
