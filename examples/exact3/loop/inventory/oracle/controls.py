"""Generate faults after binding discovery, including each step operation."""
import re

def instrument(bindings, callers):
    labels=[]
    for entry in sorted(set(re.findall(r'lo_inventory_\w+',callers))):
        match=re.search(r'pub fn '+entry+r'\([^\n]*?\) -> Result<(\w+), LaserError> \{(.*?)\n\}',bindings,re.S)
        assert match,entry
        result,body=match.groups()
        changed='!out_ret' if result=='bool' else {
            'graph':'-1', 'project':'-1', 'listing':'u64::MAX-1',
            'find_input':'u64::MAX', 'insert_input':'u64::MAX',
            'pending':'u64::MAX', 'blob':'5', 'stat':'2',
            'step':'u32::MAX', 'directories':'u32::MAX',
        }.get(entry.removeprefix('lo_inventory_'),'0')
        gate=f'let label="{entry}";'
        if entry=='lo_inventory_step':
            ops=sorted(set(re.findall(r'lo_inventory_step\(\s*\w+,\s*(\d+),',callers)))
            assert ops
            gate='let label=match operation {'+''.join(f'{op}=>"{entry}_{op}",' for op in ops)+'_=>unreachable!()};'
            labels.extend(entry+'_'+op for op in ops)
        else:
            labels.append(entry)
        bypass='\n    '+gate+'''
    if std::env::var("LO_BYPASS").as_deref()==Ok(label) { panic!("disabled {label}"); }
'''
        poison='''
    if std::env::var("LO_SPOIL").as_deref()==Ok(label) {
        eprintln!("changed {label}");
        return Ok('''+changed+''');
    }
    Ok(out_ret)'''
        assert body.count('Ok(out_ret)')==1
        bindings=bindings[:match.start(2)]+bypass+body.replace('Ok(out_ret)',poison)+bindings[match.end(2):]
    return bindings,labels

def controls(run,cmd,cwd,entries,contract=True):
    for entry in entries:
        for variable,marker in [('LO_BYPASS','disabled '),('LO_SPOIL','changed ')]:
            output=run(cmd,cwd,True,**{variable:entry})
            assert marker+entry in output and (not contract or '1 failed' in output), (entry,output[-800:])
