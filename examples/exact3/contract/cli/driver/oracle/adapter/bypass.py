"""Build isolated, original-body controls for each changed Rust entry."""
import re
import subprocess
from suite import root, rust, src, work

# Scope nested calls. For example, the original formatter calls Display,
# and Display calls is_warning. Each must consume its own K answer.
instrument = '''
std::thread_local! {
    static ACTIVE: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
    static RESTORE: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
    static OBSERVED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
pub struct Scope { previous: &'static str, pub original: bool }
impl Drop for Scope {
    fn drop(&mut self) { ACTIVE.set(self.previous); }
}
pub fn enter(name: &'static str) -> Scope {
    let original = RESTORE.get()==name;
    if original { OBSERVED.set(true); }
    Scope { previous: ACTIVE.replace(name), original }
}
pub fn restore(name: &'static str) { RESTORE.set(name); }
pub fn observed() -> bool { OBSERVED.get() }
pub fn perturb(name: &str) -> bool {
    std::env::var("DRIVER_PROBE").as_deref()==Ok(name) ||
        ACTIVE.with(|slot| std::env::var("DRIVER_ENTRY").as_deref()==Ok(slot.get()))
}
'''

def body(code,name):
    start=0
    if name=='fmt':
        start=code.index('impl std::fmt::Display for CompileError')
    match=re.search(r'^( *)[^\n]*?\bfn '+name+r'[(<]',code[start:],re.M)
    assert match,name
    a=code.index('{',start+match.start())+1
    b=code.index('\n'+match[1]+'}',a)
    return a,b,code[a:b]

def alternate(module,adapted,reference):
    names=[]
    helpers=''
    if module=='properties':
        helpers='use contract_syntax::Step;\n'
        a=reference.index('fn property_program(')
        helpers+=reference[a:body(reference,'property_program')[1]+2]
    if module=='testing':
        a=reference.index('fn compile_at(')
        helpers=reference[a:].replace('fn compile_at(', 'fn stock_compile_at(')
    if module=='lib':
        a=reference.index('fn fact_shape(')
        helpers=reference[a:body(reference,'fact_shape')[1]+2]
    # A newly changed body is automatically included. Unchanged forwards
    # and providers that never cross the K boundary are not adapter entries.
    declarations=r'^(?:pub(?:\(crate\))? )?fn (\w+)[(<]'
    public=r'^pub(?:\(crate\))? fn (\w+)[(<]'
    candidates=re.findall(declarations if module=='lib' else public,reference.split('#[cfg(test)]')[0] if module!='lib' else reference,re.M)
    if module=='lib':
        candidates+=['is_warning','fmt']
    for name in candidates:
        if name=='fact_shape': continue
        a,b,after=body(adapted,name)
        before=body(reference,name)[2]
        if module=='lib' and before==after: continue
        if module=='properties' and name in ['check_properties_path','check_suggestions_path']:
            before='let properties=props;\n'+before
        if module=='testing':
            before=before.replace('compile_at(', 'stock_compile_at(')
        key=module+'.'+name
        names.append(key)
        entry=f'\nlet _driver_scope=cli_k::enter("{key}");\nif _driver_scope.original {{\n{before}\n}} else {{\n{after}\n}}'
        adapted=adapted[:a]+entry+adapted[b:]
    return adapted+'\n'+helpers+'\n',names

def install():
    changes={}
    saved={}
    names=[]
    for module in ('lib','testing','properties'):
        path=src/(module+'.rs')
        saved[path]=path.read_text()
        original=(rust/'contract/cli/src'/path.name).read_text()
        changes[path],keys=alternate(module,saved[path],original)
        names.extend(keys)
    for path,code in changes.items(): path.write_text(code)
    return saved,names

def verify(names,expected):
    import os
    args=(work/'adapted.args').read_text().splitlines()
    args.remove(str(root/'oracle/harvest.rs'))
    i=args.index('-o')
    del args[i:i+2]
    args+=['--extern','cli_k=libcli_k.rlib']
    probe=(work/'probe.rs').read_text().replace('fn main() {','pub fn run() {')
    (work/'cases.rs').write_text(probe)
    subprocess.run(['rustc',*args,'--crate-type','rlib','cases.rs'],cwd=work,check=True)
    args+=['--extern','cases=libcases.rlib']
    # One link per restored body. The costly dependency graph is shared.
    for key in names:
        env={**os.environ,'DRIVER_ENTRY':key}
        outcome=subprocess.run(['./probe-controls'],env=env,cwd=work,timeout=45,capture_output=True)
        assert outcome.returncode or outcome.stdout!=expected, f'no observable K effect for {key}'
        source='fn main() { cli_k::restore("'+key+'"); cases::run(); assert!(cli_k::observed()); }\n'
        (work/'bypass.rs').write_text(source)
        subprocess.run(['rustc',*args,'bypass.rs'],cwd=work,check=True)
        result=subprocess.run(['./bypass'],env=env,cwd=work,timeout=45,capture_output=True)
        assert result.returncode==0 and result.stdout==expected,(key,result.stderr[-500:])
    return names
