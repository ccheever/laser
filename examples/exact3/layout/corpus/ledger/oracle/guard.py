"""A result-dependence control for each public lc_ledger forwarding entry."""
import toolchain
from group import *
from source import *
import re

sources=['adapter','score','html','candidates','report','recovery','binding']
names={name for src in sources for name in re.findall(r'^pub fn (\w+)\(',read(src),re.M)}
# Change a single legal answer at the generated Rust ABI boundary.
faults={name:'dst[0]=b\'!\';' for name in 'ledger_floor_error ledger_io ledger_rejected shape_key ledger_difference ledger_write_seed_runs ledger_check_floor representatives_verify ledger_row reduce_binding reduce_verify_clusters reduce_row reduce_publish'.split()}
faults.update(ledger_members='seeds[0]+=1;',representatives_next='out_ret=0;',representatives_seed='seed[0]^=1;',representatives_frames="dst[0]=b'!';",
              reduce_target='dst[0]+=1;',ledger_observe='row[2]^=1;',ledger_notice='out_ret=0;',main_run='out_ret=4;',representatives_fields='offsets[1]=0;',ledger_matched_seeds='flags[0]=0;',
              ledger_strata='out_ret^=1;',ledger_index='out_ret=1;',
              ledger_from_reading='out_ret=3; result.fill(0);',representatives_parse='nodes[1]=1;',
              representatives_declarations='keys[0]=b\'!\';',property_simpler='out_ret=0;',
              reduce_assess='score[0]+=1;',reduce_order='out_ret=0;',ledger_recoverable='out_ret=0;')
code=(OUT/'ledger.rs').read_text()
for symbol,change in faults.items():
    i=code.index('pub fn lc_'+symbol+'(')
    j=code.index('    Ok(out_ret)',i)
    assert j<code.index('\n}',i)
    code=code[:j]+f'    if crate::changed("{symbol}") {{ {change} }}\n'+code[j:]
(OUT/'perturbed.rs').write_text(code)
mods={**native_modules,'ledger.rs':read('record')+'''
pub fn ref_row(o:&Outcome)->String{o.row()}
pub fn ref_index(o:&Outcome)->usize{o.index()}
'''}
mods['representatives.rs']=lambda s:representatives(s)+read('html_cases').split('pub fn documents')[0]+'''
pub fn first(c:Corpus)->u8{declarations(c).keys().next().unwrap().as_bytes()[0]}
'''
mods['reduce.rs']=lambda s:native_modules['reduce.rs'](s)+read('guard_reduce')
adapter=read('adapter')+pack.replace('fn pack(', 'pub(super) fn pack(')+bridge()+read('report')+read('recovery')+read('binding')
# Wrap the actual forwarding bodies, including bodies with early returns.
# Run one bypass per process. Only that entry may take its stock result.
replacements={
    'fields':'crate::representatives::fields(line)',
    'check_floor':'Err(crate::original())',
    'score':'Ok(crate::original())',
    'binding':'Ok(crate::original())',
    'measure':'Some((Vec::new(),crate::original::<Option<Difference>>().unwrap()))',
    'declarations':'{let mut table=value;table.keys[0]=crate::original();table}',
}
for name in sorted(names):
    i=adapter.index('{',adapter.index('pub fn '+name+'('))
    j=adapter.index('\n}',i)
    replacement=replacements.get(name,'crate::original()')
    adapter=adapter[:i+1]+' let value=(||{'+adapter[i+1:j]+'})(); if crate::bypass("'+name+'"){'+replacement+'}else{value}'+adapter[j:]
main=dry()+'use adapter as lc_ledger; mod adapter {'+adapter+'}\nmod lc {include!(concat!(env!("LC_LIB"),"/perturbed.rs"));}\n'+read('guard')
exe=compile_oracle('ledger_guard',main,mods,['ledger'])
observed=run(exe).decode().splitlines()
assert set(observed)==names and len(names)==len(observed),names^set(observed)
for name in observed:
    log=run(exe,name,failure=True)
    assert ('bypassed '+name).encode() in log,name
print(len(observed),'entry bypasses refused')
if 'record' in sys.argv:
    file=folder.parent/'evidence.json'
    report=json.loads(file.read_text())
    report.update(adapter_controls=dict(entries=len(names),refused=observed))
    report['commands'].extend(COMMANDS)
    file.write_text(json.dumps(report,indent=2)+'\n')
