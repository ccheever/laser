"""A real K result must reach each public adapter entry."""
from group import *
from source import read,observe
from overlay import adapter
import re

def differential():
    src=adapter()
    entries=re.findall(r'^pub fn (\w+)\(',src,re.M)
    arms=re.findall(r'^    compare!\(\s*(\w+),',read('probes'),re.M)
    assert entries==arms,(entries,arms)
    replacements={
        'names':'dst[0]^=1','expand_repeats':'dst[0]^=1','agree':'out_ret=!out_ret',
        'measurement':'dst[0]^=1','browser':'dst[0]^=1','browser_rows':'dst[0]^=1','disagreements':'dst[0]^=1',
        'engine':'dst[0]^=1','row':'dst[0]^=1','percentage':'dst[1]^=1','percentage_failures':'dst[0]^=1',
        'engine_rows':'out_ret=0','compare':'dst[0]^=1','declared':'dst[7]+=1',
        'control':'dst[6]+=1','direction_control':'dst[0]^=1'
    }
    binding=(OUT/'computed.rs').read_text()
    for entry,(name,change) in zip(entries,replacements.items()):
        prefix='lc_observe_' if name in ['disagreements','engine_rows','compare','declared','control','direction_control'] else 'lc_computed_'
        at=binding.index('    Ok(out_ret)',binding.index('pub fn '+prefix+name+'('))
        binding=binding[:at]+f'    if crate::poison("{entry}") {{ {change}; }}\n'+binding[at:]
    body='mod adapter {\n'+src+'}\nmod lc {\n'+binding+'}\n'+read('native')
    helpers="""
pub fn probe_border(u:LayoutUnit)->String {border(u)}
pub fn probe_expand(s:&str)->String {expand_repeats(s)}
pub fn probe_panic(f:impl FnOnce()->String+std::panic::UnwindSafe)->Result<String,String> {caught(f)}
"""
    exe=compile_oracle('computed_native',body,{'computed.rs':read('fields')+read('grammar')+helpers,
        'observe.rs':lambda s:observe(s)+'\n'+read('probes')},['computed'])
    result=json.loads(run(exe))
    for entry in entries:
        run(exe,entry)
        assert ('bypass '+entry).encode() in run(exe,entry,'bypass',failure=True)
    result['bypasses_refused']=entries
    return result

if __name__=='__main__':
    source=OUT/'computed.lsrk'
    source.write_text(production('computed'))
    native(source)
    print(differential())
