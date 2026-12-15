"""Install the published dependency adapters in a second, disposable Rust mirror."""
from pathlib import Path
import contextlib,os,shutil,re,runpy,hashlib

@contextlib.contextmanager
def package(name):
    here=Path.cwd()
    try:
        os.chdir(here/'vendor/engine'/name)
        yield
    finally:
        os.chdir(here)

def build(run,work,laser):
    out=work/'dependencies'
    out.mkdir(exist_ok=True)
    os.environ.update(S=str(out),FETCH_OUT=str(out))
    def lib(name,code,abi,*flags):
        target=out/abi
        target.mkdir(exist_ok=True)
        (out/(name+'.lsrk')).write_text(code)
        if '--symbol-prefix' not in flags: flags=(*flags,'--symbol-prefix','eo'+name)
        log=run(laser,'build',out/(name+'.lsrk'),'--release','--lean',*flags,
                '--emit-abi',target,'--static-lib',target/('lib'+name+'.a'))
        matches=re.findall(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',log)
        result=[list(map(int,m)) for m in matches]
        for ok,total,left in result:assert ok+left==total
        assert (target/('lib'+name+'.a')).stat().st_size>0
        print('linked',name,result,flush=True)
        return dict(sites=result,sha256=hashlib.sha256(code.encode()).hexdigest())
    results={}
    url=Path('url.lsrk').read_text()+Path('repro/paged.lsrk').read_text()
    with package('core-fetch'):
        join=runpy.run_path('oracle/join.py')
        results['fetch']=lib('fetch',join['joined']()+'\n'+url,'abi')
        results['diagnose']=lib('diagnose',join['diagnostic'](),'diag','--target=native64')
    with package('origin-state'):
        join=runpy.run_path('oracle/join.py')
        results['state']=lib('state',join['state'](),'state','--owner','OsState')
        results['time']=lib('time',join['time_src'](),'time','--symbol-prefix','ostime')
    with package('core-eval'):
        code=''.join(Path(n).read_text() for n in Path('modules').read_text().split() if not n.endswith('_test.lsrk'))
        results['eval']=lib('ce',code,'out','--target=native64')
        route=Path('vendor/core-route')
        code=''.join(''.join(line for line in (route/(n+'.lsrk')).read_text().splitlines(True)
                              if not line.startswith(('from ','@export_abi')))+'\n' for n in (route/'order').read_text().split())
        results['redirect']=lib('redirect',code+Path('redirect.lsrk').read_text(),'out','--target=native64')
    return results

def install(tree,stage):
    with package('core-fetch'):
        crate=stage/'engine/core-fetch'
        for f in Path('oracle/adapter').glob('*.rs'):
            shutil.copyfile(f,crate/'src'/('select' if f.name=='bound.rs' else '')/f.name)
        paging=crate/'src/paging.rs'
        original=paging.read_text()
        call='k::fetch_normalize(s.as_bytes(), clean,'
        assert original.count(call)==1
        paging.write_text(original.replace(call,'k::eo_first_url(s.as_bytes(), &mut vec![0;s.len()], clean,'))
        (crate/'build.rs').write_text('''fn main() {
            for (sub,name) in [("abi","fetch"),("diag","diagnose")] {
                let dir=format!("{}/{}",env!("FETCH_OUT"),sub);
                println!("cargo:rustc-link-search=native={dir}");
                println!("cargo:rustc-link-lib=static={name}");
                println!("cargo:rerun-if-changed={dir}/lib{name}.a");
            }
        }''')
    with package('origin-state'):
        install_state(tree,stage)
    with package('core-eval'):
        install_eval(tree,stage)

# Projection of original declarations from the corresponding published
# adapter installers. Their tests and standalone workspaces are not needed.
def install_state(R,T):
    A=Path('oracle/adapter')
    D=T/'engine/origin-state'
    shutil.copy(A/'build.rs',D)
    src=R/'engine/origin-state/src'
    def lines(name,*pairs):
        text=(src/(name+'.rs')).read_text().splitlines(True)
        return ''.join(''.join(text[a-1:b]) for a,b in pairs)
    def write(name,s):
        (D/'src'/name).write_text(s)
    root='#![allow(dead_code,unused_imports)]\n'+lines('lib',(7,10),(28,52),(65,183),(197,232),(564,566))
    root+='pub mod time; pub use time::MAX_CLOCK_MS;\n'+lines('paged',(56,86))
    root+='#[cfg(test)]mod fold;\n#[cfg(test)]use fold::{Run,Step};\n#[cfg(test)]mod shapes{use super::*;\n'
    root+=lines('lib',(256,277),(289,299),(370,382)).replace('struct ','pub(super) struct ').replace('enum AdmissionJournal','pub(super) enum AdmissionJournal')
    pre,post=root.split('mod shapes{')
    root=pre+'mod shapes{'+re.sub(r'(?m)^    (\w+: )',r'    pub(crate) \1',post)+'}\n#[cfg(test)]use shapes::*;\n'
    root+=re.sub(r'const (OS_\w+): u32=(\d+)','const \\1:u32=\\2;', '\n'.join(re.findall('const OS_\\w+: u32=\\d+',Path('types.lsrk').read_text())))+'\n'
    messages=re.findall(r'const OS_MSG_(\d+): Slice\[u8\]=b(".*")',Path('messages.lsrk').read_text())
    root+='fn message(n:u32)->&\'static str{match n{'+''.join(i+'=>'+s+',' for i,s in messages)+'_=>panic!("bad status {n}")}}\n'
    root+=(A/'state.rs').read_text()
    counts=re.findall(r'pub (\w+): usize,',lines('lib',(200,232)))
    assert counts
    root+='impl OriginState{pub fn counts(&self)->OriginCounts{OriginCounts{'+''.join(('#[cfg(debug_assertions)]' if i in (8,9,10) else '')+k+':self.vm.get('+str(i+64)+') as usize,' for i,k in enumerate(counts))+'}}}\n'
    write('lib.rs',root+lines('lib',(1178,None)))
    write('fold.rs',lines('fold',(16,25),(48,52),(67,87),(128,137),(160,164),(199,205))+(A/'fold.rs').read_text())
    write('vm.rs',(A/'vm.rs').read_text())
    write('time.rs',lines('time',(1,33),(90,98),(104,129),(233,247))+(A/'time.rs').read_text()+lines('time',(332,None)))
    assert (D/'src/fold_tests.rs').read_bytes()==(src/'fold_tests.rs').read_bytes()
    assert (T/'engine/origin/development/tests/compiled.rs').read_bytes()==(R/'engine/origin/development/tests/compiled.rs').read_bytes()

def install_eval(tree,stage):
    home=Path('oracle/adapter')
    src=tree/'engine/core-eval/src'
    route=tree/'engine/core-route'
    shutil.copy(home/'build.rs',stage/'engine/core-eval')
    rs=(route/'src/lib.rs').read_text()
    start=rs.index('struct StoredRedirect')
    stop=rs.index('    rooted: bool,',start)+len('    rooted: bool,')
    fields=re.sub(r'^    (\w+:)',r'    pub \1',rs[start:stop],flags=re.M)
    (stage/'engine/core-route/src/lib.rs').write_text(rs[:start]+fields.replace('struct Stored','pub struct Stored')+rs[stop:])
    decl=(src/'lib.rs').read_text().replace("Opcode, Operand, Plan","Opcode, Plan").splitlines(True)
    harvest=Path('oracle/harvest.rs').read_text()
    with (stage/'engine/core-eval/src/lib.rs').open('w') as out:
        out.write('extern crate alloc;\n')
        for a,z in [(33,33),(42,159),(340,446),(458,470)]:
            out.writelines(decl[a-1:z])
        out.write(harvest[harvest.index('fn word'):harvest.index('fn vecrow')].replace('u32::try_from(n).expect("wire length")','narrow(n)'))
        out.write(harvest[harvest.index('fn enc('):harvest.index('mod strings_observer')])
        out.write(Path('oracle/route.rs').read_text().replace('seq(&[Value::list(rows), text(r.identity_queries()), n(0)])','scope_table(r, Value::list(rows), text(r.identity_queries()))'))
        out.write((home/'redirect.rs').read_text())
        out.write((home/'handles.rs').read_text())
        # The standalone oracle declares its own copy of this enum.
        # Core-plan requires the original nominal type at the boundary.
        bridge=(home/'bridge.rs').read_text()
        first=bridge.index('#[derive(Clone, Copy)]\npub enum ValueError {')
        end=bridge.index('pub fn check_value(',first)
        out.write(bridge[:first]+'pub use exact_core::vm::action::ValueError;\n'+bridge[end:])
        for mod in ['strings','lists','expressions']:
            out.write('pub mod '+mod+' {\n')
            out.write((home/(mod+'.rs')).read_text())
            out.write('}\n')

    # Handler addresses are ABI tokens. Build the two symbol tables from K.
    import ast
    wire=Path('wire.lsrk').read_text().splitlines()
    with (stage/'engine/core-eval/src/lib.rs').open('a') as out:
        entries=[]
        for module,table in [('op','CE_HANDLERS'),('calls','CE_CALLS')]:
            names=ast.literal_eval(next(l for l in wire if l.startswith('const '+table+':')).split('=')[1]).decode().split('\0')
            out.write('pub mod '+module+' {use super::*;\n')
            if module=='calls':
                out.write('pub fn supports(id:exact_plan::Stdlib)->bool{k::ce_roster(id as u32).unwrap()!=BAD}\npub fn handler(id:exact_plan::Stdlib)->Option<Handler>{symbol(k::ce_handler(id as u32,true).unwrap())}\n')
            for index,name in enumerate(names):
                if not name: continue
                token=index if module=='op' else 33|(index<<8)
                if name not in names[:index]:
                    out.write(f'#[inline(never)] pub fn {name}(f:&mut Frame<\'_>,s:&Step)->Result<(),Trap>{{(f.dispatch)(f.scope,{token},s)}}\n')
                entries.append(f'({token},{module}::{name})')
            out.write('}\n')
        entries.append('(62,projected)')
        out.write('static SYMBOLS:&[(u32,Handler)]=&['+','.join(entries)+'];\n')
