"""Generate controls in isolated test copies. Production has no switches."""
from pathlib import Path
import re

# Entry, early return, actual binding, altered reply, reference substitution.
entries={
 'rng':{
    'new':('Self(0)','dt_rng_new','0','Self(crate::rng::observed_seed(crate::rng::Rng::new(seed)))'),
    'next_u64':('0','dt_rng_next_u64','0','before.next_u64()'),
    'below':('1','dt_rng_below','1','before.below(n)'),
    'chance':('false','dt_rng_chance','false','before.chance(num,den)'),
    'pick':('&xs[0]','dt_rng_pick','0','before.pick(xs)'),
    'range':('0','dt_rng_range','0','before.range(lo,hi)'),
    'weighted':('0','dt_rng_weighted','0','before.weighted(weights)')},
 'census':{
    'observe':('vec![]','dt_census_observe','0','stock.into_iter().map(|f| Finding{class:f.class, at:f.at, line:f.line, reason:f.reason}).collect()'),
    'passed':('true','dt_census_passed','true','self.stock.passed()')},
 'mirror':{
    'apply':('Ok(())','dt_mirror_apply','0','stock'),
    'test_id':('None','dt_mirror_test_id','u64::MAX','self.stock.test_id(id)'),
    'preorder':('vec![]','dt_mirror_preorder','0','self.stock.preorder()')},
 'state_path':{
    'value':('None','dt_state_value','u64::MAX','crate::state_path::value(plan,step,path)'),
    'item':('None','dt_state_item','u64::MAX','crate::state_path::observed_item(text,index,open,_close)')},
 'lean_string':{'string':('String::new()','cli_string','0','contract::lean::string(s)')},
 'refusal':{'refusal_class':('"unclassified"','dt_refusal_class','0','crate::refusal_class(reason)')},
}

def copies(abi):
    folder=Path('oracle/adapter')
    pieces=[(folder/'entry_test.rs').read_text()]
    active={}
    for module,targets in entries.items():
        s=(folder/(module+'.rs')).read_text().replace('crate::dt_ffi','super::dt_ffi')
        if module=='state_path':
            s=s.replace('    dt_ffi,','').replace('fn item(', 'pub(super) fn item(')
            s='use super::dt_ffi;\n'+s
        if module=='census':
            s=s.replace(', dt_ffi};','};\nuse super::dt_ffi;')
        if module in ('mirror','census'):
            label=module.title()
            s=s.replace('struct '+label+' {','struct '+label+' { stock:crate::'+module+'::'+label+',')
        for name,(early,binding,altered,reference) in targets.items():
            n=len(active)+1
            active[binding]=(n,altered)
            owner='' if module=='refusal' else 'super::'
            match=re.search(r'\bfn '+name+r'\b[^{]*\{',s)
            assert match,(module,name)
            start=match.end()
            indent=re.match(r' *',s[s.rfind('\n',0,match.start())+1:]).group()
            end=s.index('\n'+indent+'}',start)+len(indent)+2
            before=f'if {owner}SKIP.get()=={n} {{return {early};}}'
            if module=='rng' and name!='new':
                before+='let mut before=crate::rng::Rng::new(self.0);'
            if name=='apply': before+='let stock=self.stock.apply(input);'
            if name=='observe': before+='let stock=self.stock.observe(lines);'
            body=s[start:end-1]
            s=(s[:start]+before+'let actual=(||{'+body+'})();'+
               f'if {owner}RESTORE.get()=={n} {{ {reference} }} else {{ actual }}'+s[end-1:])
        if module!='refusal':
            s='mod '+module+' {\n'+s+'\n}'
        pieces.append(s)
    proxy=['mod dt_ffi {use crate::dt_ffi as k; use k::LaserError;']
    for name,args,ret in re.findall(r'pub fn (dt_\w+|cli_string)\(([^)]*)\) -> ([^\n{]+) \{',abi):
        values=', '.join(arg.split(':')[0].strip() for arg in args.split(','))
        if name not in active:
            proxy.append(f'pub use k::{name};')
            continue
        n,altered=active[name]
        proxy.append(f'''pub fn {name}({args}) -> {ret} {{
            let answer=k::{name}({values})?;
            if super::CHANGE.get()=={n} {{
                super::REACHED.set(true);
                return Ok({altered})
            }}
            Ok(answer)
        }}''')
    return ('#![allow(dead_code, unused_imports)]\n'+'\n'.join(proxy)+'}\n'+
            '\n'.join(pieces)+f'\nconst ENTRIES:usize={len(active)};\n')
