"""The two lock tests bypass queue::run. Route Lease through process as well."""
import re, subprocess
from check import root, work, tree, run, overlay, files, laser, os, json, shutil, commands
from suite import targets, cargo, policy
from controls import instrument

def joint():
    base=work/'graph'
    dest=work/'joint'
    lib=overlay(dest)
    src=lib/'src'
    process=root.parent/'process'
    abi=base/'abi'
    cc=json.loads(run([laser,'build','combined.lsrk','--release','--lean','--json','--static-lib','libloop.a','--emit-abi','abi'],base))
    assert cc['ok'] and cc['verification_mode']=='lean4'
    instrument(lib,base)
    queue=src/'queue.rs'
    original=queue.read_text()
    adapter='\n'.join((root/'oracle/adapter'/name).read_text() for name in ('bridge.rs','run.rs'))
    adapter=adapter.replace('include!(concat!(env!("QUEUE_BUILD"), "/abi/queue.rs"));','include!("queue_bindings.rs");')
    # Observe the same stable verdict fields as the reference, including order.
    # Keep the pin's classifier only on this reporting path.
    observer=(root/'oracle/observe.rs').read_text()
    observer=observer[:observer.index('fn verify_gate(')]+observer[observer.index('fn observe('):]
    observer+=original[original.index('fn refusal_kind('):original.index('fn refusal_summary(')]
    adapter=adapter.replace('fn run(', 'fn stock_run(')+'\n'+observer
    verify=(root/'oracle/observe.rs').read_text()
    verify=verify[verify.index('    let g = &gate.verdict;'):verify.index('fn observe(')]
    adapter=adapter.replace('fn verify(', 'fn check_result(')+"""
fn verify(gate: &GateReport, view: &Path, tree: &str, timeout: u64) -> Result<(), String> {
    let result = check_result(gate, view, tree, timeout);
"""+verify
    queue.write_text(original[:original.index('fn run(')]+adapter+'\n'+original[original.index('#[cfg(test)]\nmod tests;'):])
    shutil.copy(policy/'oracle/adapter/owners.rs',src/'owners.rs')
    pieces=src/'pieces.rs'
    old=pieces.read_text()
    pieces.write_text(old[old.index('pub(crate) const REPLAY:'):old.index('pub(crate) fn replay_bounds')]+(policy/'oracle/adapter/pieces.rs').read_text())
    shutil.copy(process/'oracle/adapter/lease.rs',src/'lease.rs')
    rust=(process/'oracle/adapter.py').read_text()
    start=rust.index('pub(crate) fn lo_failure(')
    with (src/'process.rs').open('a') as f:
        f.write('\n#[path="process_k.rs"] pub(crate) mod k;\n'+rust[start:rust.index('\n}',start)+2]+'\n')
    binding=(abi/'process.rs').read_text()
    key='pub fn lo_process_step('
    pos=binding.index('{',binding.index(key))+1
    (src/'process_k.rs').write_text(binding[:pos]+'\ncrate::pieces::entered("process-step");\n'+binding[pos:])
    build=lib/'build.rs'
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
        let path=env!("QUEUE_BUILD");
        println!("cargo:rustc-link-search=native={path}");
        println!("cargo:rustc-link-lib=static=loop");
        println!("cargo:rustc-link-arg-bins={path}/libloop.a");
        println!("cargo:rerun-if-changed={path}/libloop.a");'''))
    for file in files: assert (tree/file).read_bytes()==(dest/file).read_bytes()
    (base/'policy_hits').write_text('')
    for name in ['runs','gates']: (dest/name).write_text('')
    env=dict(os.environ,QUEUE_OBSERVE=str(dest),CARGO_TARGET_DIR=str(work/'joint-target'),QUEUE_BUILD=str(base),POLICY_BUILD=str(base),LO_POLICY_TRACE=str(base/'policy_hits'))
    log=run(cargo+targets['lib'],dest,env=env)
    cases=set(re.findall(r'^test (queue::\S+) \.\.\. ok$',log,re.M))
    expected={name for f in files if f.startswith('loop/src/') for name in re.findall(r'^#\[test\]\s*fn (\w+)',(tree/f).read_text(),re.M)}
    assert {x.split('::')[-1] for x in cases}==expected
    hits={}
    for name in ['entered','policy_hits']:
        for line in (base/name).read_text().splitlines():
            case,op=line.rsplit(' ',1)
            if case not in cases: continue
            group='queue' if name=='entered' else 'lease' if op=='process-step' else 'policy'
            hits.setdefault(case,set()).add(group)
    assert cases==hits.keys(),cases-hits.keys()
    matched={}
    for name in ['runs','gates']:
        actual=(dest/name).read_text().splitlines()
        # The observer runs the library first, serially, then the CLI cases.
        expected=(work/'observe'/name).read_text().splitlines()[:len(actual)]
        assert len(actual)==dict(runs=46,gates=32)[name] and actual==expected,(name,[(a,b) for a,b in zip(actual,expected) if a!=b][:2])
        matched[name]=len(actual)
    return dict(passed=len(cases),matched=matched,cases={s:sorted(g) for s,g in sorted(hits.items())},
                command='cargo '+' '.join(cargo[1:]+targets['lib']),archive='combined.lsrk',approved=cc['lean_approved'],
                residual=cc['lean_total']-cc['lean_approved'])

def receipts():
    base=work/'graph'
    dest=work/'joint'
    env=dict(os.environ,QUEUE_OBSERVE=str(dest),CARGO_TARGET_DIR=str(work/'joint-target'),
             QUEUE_BUILD=str(base),POLICY_BUILD=str(base),LO_POLICY_TRACE=str(base/'policy_hits'))
    cmd=cargo+targets['cli']
    commands.append('combined '+' '.join(cmd))
    log=work/'joint-cli.log'
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=dest,env=env,stdout=f,stderr=subprocess.STDOUT)
    def cases(path):
        return dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)',path.read_text(),re.M))
    actual=cases(log)
    assert actual and actual==cases(work/'stock-cli.log'),log.read_text()[-1500:]
    failed=sorted(case for case,answer in actual.items() if answer=='FAILED')
    assert (p.returncode==0)==(not failed)
    matched={}
    for name in ['runs','gates']:
        observed=(work/'observe'/name).read_text().splitlines()
        rows=(dest/name).read_text().splitlines()
        assert rows==observed,(name,len(rows),len(observed),[(a,b) for a,b in zip(rows,observed) if a!=b][:2])
        matched[name]=len(rows)
    return dict(passed=len(actual)-len(failed),failed=failed,exit=p.returncode,matched_including_library=matched)

if __name__=='__main__':
    result=joint()
    print(result['passed'])
    (work/'joint.json').write_text(json.dumps(result,indent=2)+'\n')
