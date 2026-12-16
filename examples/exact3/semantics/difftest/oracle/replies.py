"""Perturb completed ABI results only inside the selected adapter call."""
import re

scope=r'''
thread_local! { static DT_ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
struct DtScope(bool);
impl Drop for DtScope { fn drop(&mut self){DT_ACTIVE.set(self.0);} }
fn dt_scope(selected:bool)->(DtScope,bool){
    let old=DT_ACTIVE.get();
    let alter=selected && std::env::var_os("DT_ALTER_REPLY").is_some();
    DT_ACTIVE.set(old || alter);
    (DtScope(old),selected && !alter)
}
'''

def proxy(body,abi):
    alias=re.search(r'use (bindings?)::ffi as dt_ffi;',body)
    assert alias
    out=['#[allow(dead_code,unused_imports)] mod dt_ffi {use crate::'+alias[1]+'::ffi as k;use k::LaserError;']
    for name,args,ret in re.findall(r'pub fn (dt_\w+)\(([^)]*)\) -> ([^\n{]+) \{',abi):
        values=', '.join(v.split(':')[0].strip() for v in args.split(','))
        bad='!answer' if 'bool' in ret else '0'
        if name in ('dt_digest_init','dt_digest_add'):bad='{*left=0;*right=0;answer}'
        if name=='dt_observe_value':bad='{dst.fill(32);answer}'
        if name=='dt_property_step':bad='{*flags=0;0}'
        if name=='dt_prepare':bad='if answer==2 {1} else {answer}'
        if name=='dt_batch_result':bad='if answer==1 {4} else {answer}'
        if name=='dt_batch_plan':bad='{plan[1]=0; answer}'
        if name=='dt_batch_claim':bad='u64::MAX'
        if name=='dt_types_literal':bad='if answer==1 {2} else {1}'
        if name=='dt_cli_verify':bad='1'
        if name=='dt_verify_list':
            out.append('pub use k::dt_verify_list;')
            continue
        out.append(f'''pub fn {name}({args}) -> {ret} {{
            let answer=k::{name}({values})?;
            if crate::DT_ACTIVE.get() {{
                eprintln!("changed {name}");
                return Ok({bad});
            }}
            Ok(answer)
        }}''')
    body=body.replace(alias[0],scope+'\n'.join(out)+'}')
    # input() reads a bit in the Step returned by K during construction.
    body=body.replace('self.flags & 4 != 0','{let hit=self.flags & 4 != 0; if crate::DT_ACTIVE.get(){eprintln!("changed dt_property_step.input");!hit}else{hit}}')
    return body

def intercept(body,abi):
    body=proxy(body,abi)
    def arm(m):
        return 'let (_scope,early)=crate::dt_scope('+m[1]+');if early'
    body,n=re.subn(r'if ((?:skip|bypass)\("\w+"\))',arm,body)
    assert n
    return body,n
