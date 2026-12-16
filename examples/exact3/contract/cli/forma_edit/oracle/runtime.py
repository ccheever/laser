"""Differential test of the actual adapters, including one bypass per binding."""
from stage import *
import artifacts, suites, install, re, json, hashlib

def probe(linked):
    saved={}
    def change(p,s):
        saved[p]=p.read_bytes()
        p.write_text(s)
    try:
        for section in (here/'runtime.rs').read_text().split('// MODULE ')[1:]:
            module,body=section.split('\n',1)
            p=src/('forma_'+module+'.rs')
            change(p,p.read_text()+r'''
#[test]
fn fe_runtime() {
    macro_rules! out { ($($arg:expr),+) => {
        $(println!("FE_ANSWER {} {:?}",stringify!($arg).replace('\n'," "),$arg);)+
    }}
'''+body+'\n}\n')
        if linked:
            p=src/'fe.rs'
            def instrument(m):
                name=m[2]
                # A zero line count would ask for unbounded output retries.
                skipped='Err(LaserError::OverflowTrap)' if name=='forma_lines' else 'Ok(Default::default())'
                if name=='cli_fe_member':skipped='Ok(true)'
                bad='true' if name=='cli_fe_member' else 'Default::default()'
                return f'if std::env::var("FE_SKIP").as_deref()==Ok("{name}") {{return {skipped};}}\n'+m[1]+f'\n    println!("FE_HIT {name}");\n    if std::env::var("FE_BAD").as_deref()==Ok("{name}") {{out_ret={bad};}}'
            change(p,re.sub(r'(    let st = unsafe \{ laser_(cli_\w+)\(.*)',instrument,p.read_text()))
            design=src/'fe_design.rs'
            if design.exists():
                change(design,re.sub(r'(    let st = unsafe \{ laser_(forma_\w+)\(.*)',instrument,design.read_text()))
        records=artifacts.build()
    finally:
        for p,data in saved.items():p.write_bytes(data)
    binary,=[m['executable'] for m in records if m['reason']=='compiler-artifact' and m['target']['name']=='contract' and m['profile']['test'] and m.get('executable')]
    def run(skip,bad=""):
        r=subprocess.run([binary,'fe_runtime','--nocapture','--test-threads=1'],cwd=tree,env=dict(suites.environment(),FE_SKIP=skip,FE_BAD=bad),text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=30)
        (work/('runtime-'+(skip or bad and 'bad-'+bad or ('linked' if linked else 'stock'))+'.log')).write_text(r.stdout)
        if not skip and not bad and r.returncode:print(r.stdout[-2000:]);r.check_returncode()
        return r.returncode,re.findall('FE_ANSWER (.*)',r.stdout),set(re.findall('FE_HIT ((?:cli|forma)_\\w+)',r.stdout))
    _,answers,hits=run('')
    assert answers
    if not linked:return answers
    names=set(re.findall(r'crate::fe::(cli_\w+)\(',''.join(p.read_text() for p in (here/'adapter').glob('*.rs'))))
    names.update(re.findall(r'crate::fe::(cli_\w+)\(', (here/'seams.py').read_text()))
    if design.exists():
        names.update(re.findall(r'k::(forma_\w+)\(',(here/'adapter/design.rs').read_text()))
    assert hits==names,(hits-names,names-hits)
    controls={}
    for name in sorted(names):
        status,changed,used=run(name)
        assert name not in used
        controls[name]='test failed' if status else 'answer changed' if answers!=changed else 'unchanged'
        if name.startswith(('cli_fe_', 'cli_history_', 'cli_revert_', 'cli_param_')) or name in ('cli_line_of','cli_splice'):
            status,changed,used=run('',name)
            assert name in used
            controls['replace '+name]='test failed' if status else 'answer changed' if answers!=changed else 'unchanged'
    print(controls,flush=True)
    return answers,controls

def compare(stock):
    answers,controls=probe(True)
    assert answers==stock, [(a,b) for a,b in zip(answers,stock) if a!=b]
    assert 'unchanged' not in controls.values(),controls
    return dict(command='contract-test fe_runtime --nocapture --test-threads=1',answers=len(answers),
                sha256=hashlib.sha256(json.dumps(answers).encode()).hexdigest(),bypassed=controls)
if __name__=='__main__':
    stage()
    stock=probe(False)
    install.install()
    print(compare(stock))
