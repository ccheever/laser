"""Build the vendored evaluator and its K route callback in separate modules."""
from pathlib import Path
import ast, re
from check import d,env,laser,run
src=Path('vendor/eval')
def build():
    libs={}
    for name in ['ce','redirect']:
        if name=='ce':
            files=[src/p for p in (src/'modules').read_text().split() if not p.endswith('test.lsrk')]
        else:
            route=src/'vendor/core-route'
            files=[route/(p+'.lsrk') for p in (route/'order').read_text().split()]+[src/'redirect.lsrk']
        parts=[]
        for f in files:
            text=f.read_text()
            if f.parent!=src:
                text=re.sub('^(from .*|@export_abi)\n','',text,flags=re.M)
                text=text.replace('pub fn ','fn ')
            parts.append(text)
        program=d/(name+'.lsrk')
        program.write_text('\n'.join(parts))
        log=run(laser,'build',program,'--release','--lean','--emit-abi',d,'--static-lib',d/('lib'+name+'.a'))
        libs[name]=re.search(r'\d+/\d+ CheckIr sites approved by Lean, \d+ residual',log)[0]
    return libs

def install_eval(w):
    # Use the same Scope, Trap and handler projections as core-eval's adapter.
    # Limit the substitution to the session's observed evaluator.
    route=w/'engine/core-route/src/lib.rs'
    rs=(Path(env['RUST_TREE'])/'engine/core-route/src/lib.rs').read_text()
    start=rs.index('struct StoredRedirect')
    stop=rs.index('    rooted: bool,',start)+len('    rooted: bool,')
    fields=re.sub(r'^    (\w+:)',r'    pub \1',rs[start:stop],flags=re.M)
    route.write_text(rs[:start]+fields.replace('struct Stored','pub struct Stored')+rs[stop:])
    decl=(w/'engine/core-eval/src/lib.rs').read_text().replace('Opcode, Operand, Plan','Opcode, Plan').splitlines(True)
    home=src/'oracle/adapter'
    harvest=(src/'oracle/harvest.rs').read_text()
    parts=['extern crate alloc;']
    for a,z in [(33,33),(42,159),(340,446),(458,470)]:
        parts.append(''.join(decl[a-1:z]))
    parts.append(harvest[harvest.index('fn word'):harvest.index('fn vecrow')].replace('u32::try_from(n).expect("wire length")','narrow(n)'))
    parts.append(harvest[harvest.index('fn enc('):harvest.index('mod strings_observer')])
    parts.append((src/'oracle/route.rs').read_text().replace('seq(&[Value::list(rows), text(r.identity_queries()), n(0)])','scope_table(r, Value::list(rows), text(r.identity_queries()))'))
    for f in ('redirect','handles','bridge'):
        parts.append((home/(f+'.rs')).read_text())
    for mod in ['strings','lists','expressions']:
        parts.extend(['pub mod '+mod+' {',(home/(mod+'.rs')).read_text(),'}'])
    wire=(src/'wire.lsrk').read_text().splitlines()
    entries=[]
    for module,table in [('op','CE_HANDLERS'),('calls','CE_CALLS')]:
        names=ast.literal_eval(next(l for l in wire if l.startswith('const '+table+':')).split('=')[1]).decode().split('\0')
        parts.append('pub mod '+module+' {use super::*;')
        if module=='calls':
            parts.append('pub fn supports(id:exact_plan::Stdlib)->bool{k::ce_roster(id as u32).unwrap()!=BAD}\npub fn handler(id:exact_plan::Stdlib)->Option<Handler>{symbol(k::ce_handler(id as u32,true).unwrap())}')
        for index,name in enumerate(names):
            if not name: continue
            token=index if module=='op' else 33|(index<<8)
            if name not in names[:index]:
                parts.append(f"#[inline(never)] pub fn {name}(f:&mut Frame<'_>,s:&Step)->Result<(),Trap>{{(f.dispatch)(f.scope,{token},s)}}")
            entries.append(f'({token},{module}::{name})')
        parts.append('}')
    entries.append('(62,projected)')
    parts.append('static SYMBOLS:&[(u32,Handler)]=&['+','.join(entries)+'];')
    text='\n'.join(parts)
    for name in ['ce','redirect']:
        text=text.replace('include!(concat!(env!("S"), "/out/'+name+'.rs"));','pub use exact_plan_observe::'+name+'::*;')
    (w/'session/src/wait_eval.rs').write_text('#![allow(dead_code,unused_imports)]\n'+text)
if __name__=='__main__': print(build())
