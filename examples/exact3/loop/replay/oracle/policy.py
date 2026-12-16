"""Exercise the policy group's published replay_bounds entry in the overlay."""
import json, re, shutil
from pathlib import Path

def build(c):
    folder=c.work/'bounds'
    folder.mkdir(exist_ok=True)
    root=Path('../policy')
    shutil.copy('../types.lsrk',folder)
    # As in policy/oracle/check.py, join the TOML reader to the base.
    modules=['base/fields','base/number','base/text','toml/reader','toml/position',
             'toml/diagnostic','toml/render','toml/projection']
    lines=[s for m in modules for s in (root/'vendor'/(m+'.lsrk')).read_text().splitlines()
           if not s.startswith('from "')]
    (folder/'base.lsrk').write_text('\n'.join(lines)+'\n')
    body='\n'.join((root/n).read_text() for n in (root/'order').read_text().splitlines())
    imports=re.findall(r'^from "(?!types).*?" import (.+)',body,re.M)
    source='from "base.lsrk" import '+', '.join(imports)+'\n'+re.sub(r'^from "(?!types).*?\n','',body,flags=re.M)
    (folder/'policy.lsrk').write_text(source)
    args=['build','policy.lsrk','--release','--lean','--json','--emit-abi','abi','--static-lib','libpolicy.a']
    val=json.loads(c.run([c.laser]+args,cwd=folder))
    assert val['ok'] and val['verification_mode']=='lean4'
    return dict(command='laser '+' '.join(args),approved=val['lean_approved'],
                residual=val['lean_total']-val['lean_approved'])

def install(folder,work):
    policy=work/'bounds'
    src=folder/'loop/src/pieces.rs'
    helper=Path('../policy/oracle/adapter/pieces.rs').read_text()
    loans=helper[helper.index('pub(crate) fn loans('):helper.index('fn table(')]
    bounds=helper[helper.index('pub(crate) fn replay_bounds('):helper.index('#[cfg(test)]\npub(crate) fn check_transition(')]
    bounds=bounds.replace('entered("bounds");','assert!(std::env::var_os("DISABLE_REPLAY_BOUNDS").is_none(),"disabled bounds");')
    text=src.read_text()
    orig=text[text.index('pub(crate) fn replay_bounds('):text.index('#[cfg(test)]\nmod tests;')]
    src.write_text(text.replace(orig,'mod k {include!(r"'+str(policy/'abi/policy.rs')+'");}\n'+loans+bounds))
    p=folder/'loop/build.rs'
    p.write_text(p.read_text().replace('fn main() {',f'''fn main() {{
    println!(r"cargo:rustc-link-search=native={policy}");
    println!("cargo:rustc-link-lib=static=policy");'''))

def compare(c,folder):
    import integration
    install(folder,c.work)
    tests=['a_ceiling_parser_only_edit','replay_counts_only_real_shared_writers','replay_charges_the_larger_temperature',
           'the_gate_refuses_excess_visits','a_model_only_edit_replays_with_the_changed_worker_cap']
    r,s=integration.run_cases(folder,c.work,'policy',c.cargo+tests+['--test-threads=1'])
    assert r['passed']==len(tests) and not r['exit'],s[-1500:]
    path=re.search(r'Running unittests .*? \((.+)\)',s)[1]
    disabled,s=integration.run_cases(folder,c.work,'policy-off',[path,tests[0]],DISABLE_REPLAY_BOUNDS='1')
    assert disabled['exit'] and disabled['failures'] and 'disabled bounds' in s,s[-1000:]
    return r

if __name__=='__main__':
    import check as c,install as bindings
    result=build(c)
    print(result,flush=True)
    folder=c.work/'examples'
    shutil.rmtree(folder/'loop')
    shutil.copytree(c.tree/'loop',folder/'loop',copy_function=shutil.copy)
    bindings.install(folder,c.stage)
    result['overlay']=compare(c,folder)
    (c.work/'policy.json').write_text(json.dumps(result))
    print(result)
