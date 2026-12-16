"""Check the six shared Plan methods even if Rust calls K and discards its answer."""
import os
from pathlib import Path
import re
import subprocess

# The numbers are the operation tags passed through the two Plan bindings.
methods = {1:'add_hatch',2:'add_view',3:'set_module_substitute',4:'set_tool_face',
           5:'view_named',6:'package_extensions'}

def body(code,method):
    signature=re.search(r'(?m)^    pub fn '+method+r'\b[^{]*\{',code)
    end=code.index('\n    }',signature.end())
    return signature.end(),code[signature.end():end]

def instrument(code,bindings):
    stock=(Path(os.environ['RUST_TREE'])/'plan/src/lib.rs').read_text()
    # In the faulty branch still call the actual adapter. Redirect writes
    # to a clone, then return the unmodified Rust implementation's answer.
    for tag,name in methods.items():
        start,adapter=body(code,name)
        _,rust=body(stock,name)
        discard='let _ = '+adapter.strip()+';'
        if tag<=4:
            discard='let mut discarded=self.clone(); '+discard.replace('(self,','(&mut discarded,')
        branch=f'\n        if plan_semantics_k::use_stock({tag}) {{ {discard} return {{ {rust} }}; }}'
        code=code[:start]+branch+code[start:]
    bindings+='''
pub fn use_stock(tag:u32) -> bool {
    std::env::var("PLAN_STOCK").ok().and_then(|s|s.parse().ok())==Some(tag)
}
pub fn perturb(tag:u32) -> bool {
    if std::env::var("PLAN_PERTURB").ok().and_then(|s|s.parse().ok())==Some(tag) {
        eprintln!("perturbed {}",tag);
        true
    } else { false }
}
'''
    # Change only successful answers, after K returned. Use a different
    # platform/visibility, an existing string ID or an absent lookup.
    for fn,patch in [
        ('apply','''if crate::perturb(op) && out_ret <= 5 {
            match op {
                1 => result[1]^=1,
                2 => result[3]^=1,
                _ => result[0]=0,
            }
        }'''),
        ('catalog','''if crate::perturb(if list {6} else {5}) {
            out_ret=if list {0} else {u32::MAX};
        }''')]:
        start=bindings.index('pub fn plan_semantics_'+fn+'(')
        pos=bindings.index('    Ok(out_ret)',start)
        bindings=bindings[:pos]+patch+'\n'+bindings[pos:]
    return code,bindings

def check(binary,work,baseline):
    rejected={}
    for tag,name in methods.items():
        env=dict(os.environ,PLAN_PERTURB=str(tag))
        for stock in (False,True):
            env['PLAN_STOCK']=str(tag) if stock else ''
            p=subprocess.run([binary],cwd=work,capture_output=True,env=env)
            assert f'perturbed {tag}\n'.encode() in p.stderr,(name,stock,p.stderr[-180:])
            # Correct adapters must expose a changed answer. Substituting
            # stock Rust must defeat that sensitivity check on every method.
            changed=p.returncode!=0 or p.stdout!=baseline
            assert changed!=stock,(name,stock,p.returncode,p.stderr[-180:])
        rejected['stock_'+name]=dict(driver='probes',called_k=True,stock_answer_rejected=True)
    return rejected
