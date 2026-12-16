"""Required ABI calls are an independent contract, including step operations."""
import re

LIBRARY = (
    'lo_inventory_batch_argv', 'lo_inventory_blob', 'lo_inventory_capture',
    'lo_inventory_content', 'lo_inventory_digest', 'lo_inventory_directories',
    'lo_inventory_find_input', 'lo_inventory_format_error', 'lo_inventory_graph',
    'lo_inventory_input', 'lo_inventory_insert_input', 'lo_inventory_listing',
    'lo_inventory_pending', 'lo_inventory_project', 'lo_inventory_report',
    'lo_inventory_resolve_link',
    'lo_inventory_selection', 'lo_inventory_stat', 'lo_inventory_step_1',
    'lo_inventory_step_2', 'lo_inventory_step_4', 'lo_inventory_step_6',
    'lo_inventory_store', 'lo_inventory_tally', 'lo_inventory_tracked',
    'lo_inventory_under', 'lo_inventory_validate',
)
BUILD = ('lo_inventory_step_5',)
STEP = 'lo_inventory_step'
SELECTION = ('lo_inventory_selection',)

def require_calls(callers, required):
    calls=set(re.findall(r'\b(lo_inventory_\w+)\s*\(',callers))
    if STEP in calls:
        calls.remove(STEP)
        calls.update(STEP+'_'+op for op in re.findall(
            r'\blo_inventory_step\s*\(\s*\w+\s*,\s*(\d+)\s*,',callers))
    missing=set(required)-calls
    unexpected=calls-set(required)
    if missing or unexpected:
        raise AssertionError(f'K calls missing {sorted(missing)}, unexpected {sorted(unexpected)}')

def selection_regression(tree):
    from pathlib import Path
    require_calls(Path('oracle/adapter/selection.rs').read_text(),SELECTION)
    # The auditor's replacement must fail even before compiling Rust.
    stock=(tree/'loop/src/work/selection_tests.rs').read_text()
    try:
        require_calls(stock,SELECTION)
    except AssertionError as error:
        assert "missing ['lo_inventory_selection']" in str(error),error
        return SELECTION[0]
    raise AssertionError('stock selection adapter accepted')

def instrument(bindings, callers, required=LIBRARY):
    require_calls(callers,required)
    ops=[label[len(STEP)+1:] for label in required if label.startswith(STEP+'_')]
    for entry in sorted({STEP if label.startswith(STEP+'_') else label for label in required}):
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
            assert ops
            gate='let label=match operation {'+''.join(f'{op}=>"{entry}_{op}",' for op in ops)+'_=>unreachable!()};'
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
    return bindings

def controls(run,cmd,cwd,entries,contract=True):
    refused=[]
    for entry in entries:
        for variable,marker in [('LO_BYPASS','disabled '),('LO_SPOIL','changed ')]:
            output=run(cmd,cwd,True,**{variable:entry})
            assert marker+entry in output and (not contract or '1 failed' in output), (entry,output[-800:])
        refused.append(entry)
    return refused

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
