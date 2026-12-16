"""A real K result must reach each public adapter entry."""
from group import *
from linked import imports
from source import read,observe
from overlay import adapter
from transport import transport
import re

def differential():
    src=adapter()
    entries=re.findall(r'^pub fn (\w+)\(',src,re.M)
    entries+=['page_properties','page_links','wide']
    arms=re.findall(r'^    compare!\(\s*(\w+),',read('probes'),re.M)
    assert entries==arms,(entries,arms)
    replacements={
        'labels':'ends[0]-=1','expand_repeats':'dst[0]^=1','agree':'out_ret=!out_ret',
        'measurement':'dst[0]^=1','browser':'dst[0]^=1','browser_rows':'dst[0]^=1','disagreements':'dst[0]^=1',
        'project':'dst[0]^=1','project_row':'dst[0]^=1','percentage':'dst[1]^=1','percentage_failures':'dst[0]^=1',
        'page_step':'out_ret=2','compare':'dst[0]^=1','declared':'dst[7]+=1',
        'control':'dst[6]+=1','direction_control':'dst[0]^=1',
        'controls':'dst[6]+=1','declarations':'out_ret=0','session':'out_ret=8',
        'page':'rows[6]=0', 'page_links':'if links.len()>1 { links.swap(0,1); }', 'wide':'out_ret=2'
    }
    assert len(entries)==len(replacements)
    binding=(OUT/'computed.rs').read_text()
    for entry,(name,change) in zip(entries,replacements.items()):
        if name=='project_row': name='project'
        prefix='lc_observe_' if name in ['disagreements','page_step','page','page_links','wide','compare','declared','control','direction_control','controls','declarations','session'] else 'lc_computed_'
        at=binding.index('    Ok(out_ret)',binding.index('pub fn '+prefix+name+'('))
        binding=binding[:at]+f'    if crate::poison("{entry}") {{ {change}; }}\n'+binding[at:]
    body='mod adapter {\n'+src+'}\nmod lc {\n'+binding+'}\n'+read('native')
    # Run both the original and the overlaid provider over real child pipes.
    # Only the external executable changes. The test binary is the responder.
    browser=(SRC/'browser.rs').read_text().split('#[cfg(test)]\nmod tests')[0]
    for name,code in [('original_pipe',browser),('adapted_pipe',transport(browser))]:
        command='Command::new("bun")\n            .arg(script)'
        assert code.count(command)==1
        code=code.replace(command,'Command::new(std::env::current_exe().unwrap()).arg("mock")')
        body+='\nmod '+name+' {\n'+code.replace('crate::lc_computed::','crate::adapter::')+'\n}\n'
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
    source.write_text(imports()+production('computed'))
    native(source)
    print(differential())
