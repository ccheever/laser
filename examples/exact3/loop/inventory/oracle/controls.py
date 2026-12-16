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
    if std::env::var_os("LO_TRACE").is_some() { eprintln!("visit={label}"); }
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

def stock_api(src):
    """Compile the pinned Rust API beside the overlay only in the contract test."""
    import shutil
    stock=src/'stock'
    stock.mkdir()
    for path in ('work.rs','work','tree.rs','lock.rs','lockfiles.rs'):
        if (src/path).is_dir(): shutil.copytree(src/path,stock/path)
        else: shutil.copy(src/path,stock/path)
    tree=stock/'tree.rs'
    # The stock tree must use the stock Work, including its original map.
    tree.write_text(tree.read_text().replace('crate::work::Work','super::work::Work'))
    lib=(src/'lib.rs').read_text()
    methods=lib[lib.index('use serde::{Deserialize, Serialize};'):lib.index('#[cfg(test)]')]
    (stock/'mod.rs').write_text('''pub(super) mod work;
pub(super) mod tree;
pub(super) mod lock;
pub(super) mod lockfiles;
'''+methods.replace('\nfn ', '\npub(super) fn '))

def substitutions(run,cmd,cwd,entries):
    # Discover the public calls that use each ABI entry. Some share a
    # fixture or a Rust type, so route the whole affected case to stock.
    log=run(cmd+['--nocapture'],cwd,LO_TRACE='1')
    assert '1 passed' in log
    routes={entry:set() for entry in entries}
    for section in log.split('case=')[1:]:
        name=section.splitlines()[0]
        for label in re.findall(r'visit=(lo_inventory_\w+)',section):
            routes[label].add(name)
    for entry,names in routes.items():
        assert names,entry
        # The same poison must now go undetected by the public assertions.
        # A check accepting this successful test would accept a Rust fallback.
        log=run(cmd+['--nocapture'],cwd,LO_STOCK=','.join(sorted(names)),LO_SPOIL=entry)
        assert '1 passed' in log and 'changed '+entry not in log,(entry,log[-600:])
        assert set(re.findall(r'stock=(\w+)',log))==names
    return {entry:sorted(names) for entry,names in routes.items()}
