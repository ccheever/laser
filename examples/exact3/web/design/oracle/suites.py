"""Rebuild unmodified tests and retain failures in both configurations."""
import json, os, re, sys
from integrate import dest, execute, routes, stage_tree, targeted, tree
from capture import capture
from stage import root, work
from adapter.install import install, add_sources, add_verdicts, add_owner
from forma import adapt
from join_edits import edits
import witness

def save(key,value):
    (work/(key+'.json')).write_text(json.dumps(value,indent=2)+'\n')
    return value

def read(key):
    return json.loads((work/(key+'.json')).read_text())

def scoped():
    # Keep a separate scoped link with Forma. The broad run leaves the
    # dependency graph of the original crate intact outside web.
    edits(True)
    install(tree,dest)
    add_sources(dest)
    add_verdicts(dest)
    adapt(tree,dest)
    os.environ['DESIGN_FORMA']='1'
    result=execute('linked-forma',True,extra=targeted)
    execute('extended-unit',True,extra=['--lib','tokens::'])
    save('capture-linked',capture('capture-linked',True))
    witness.supplemental(dest/'web/src','scoped')
    witness.save('scoped',dest/'web/src',['probe-scoped','linked-forma','extended-unit','capture-linked'])
    owned()
    return result

def owned():
    import storage
    storage.build()
    import imports
    imports.build()
    add_owner(dest)
    from adapter.install import add_imports
    add_imports(dest)
    import styles
    from adapter.install import add_styles
    styles.build()
    add_styles(dest)
    from adapter.install import add_errors
    add_errors(dest)
    os.environ['DESIGN_STYLES']=str(work/'libdesign_styles.rlib')
    os.environ['DESIGN_IMPORTS']=str(work/'libdesign_imports.rlib')
    os.environ['DESIGN_FORMA']='1'
    os.environ['DESIGN_LOG']=str(work/'libdesign_storage.rlib')
    witness.owner_links()
    execute('linked-owner',True,extra=targeted)
    execute('owner-unit',True,extra=['--lib','tokens::'])
    save('capture-owner',capture('capture-owner',True))
    witness.supplemental(dest/'web/src','owners')
    witness.save('owners',dest/'web/src',['probe-owners','linked-owner','owner-unit','capture-owner'])

def negative():
    f=dest/'web/src/tokens.rs'
    src=f.read_text()
    normal='k::web_design_prepare_source(changes,sheet,false).unwrap()'
    assert src.count(normal)==1
    try:
        f.write_text(src.replace(normal,'0i32'))
        name='kept_style_edits_compare_script_parts_and_viewport_policy'
        result=execute('bypass',True,extra=['--test','token_shape','--','--exact',name])
        assert result['failed']==1 and result['failures']==[name]
    finally:
        f.write_text(src)
    return result

def stock():
    os.environ.pop('DESIGN_FORMA',None)
    os.environ.pop('DESIGN_LOG',None)
    os.environ.pop('DESIGN_IMPORTS',None)
    os.environ.pop('DESIGN_STYLES',None)
    # A previous supplemental run may have staged a real Forma directory.
    # Restore the pinned source in scratch before Cargo resolves it again.
    stage_tree()
    ref=execute('reference',extra=targeted)
    save('capture-stock',capture('capture-stock',False))
    execute('stock-dependent',False,routes)
    execute('stock-web')
    witness.supplemental(dest/'web/src','stock')
    return ref

def diagnostics(run):
    if not run.get('output'): return {}
    text=(root/run['output']).read_text()
    # Compare after excluding per-run details. Never edit captured blocks.
    text=re.sub(r'\$TMPDIR/\.tmp[a-zA-Z0-9]{6}/','$TMPDIR/.tmp/',text)
    text=re.sub(r'(?m)^\(fail\) \(unnamed\) \[[0-9.]+ms\]$','(fail) (unnamed) [elapsed]',text)
    rows={}
    for name,raw in re.findall(r'^---- (\S+) stdout ----\n(.*?)(?=^---- |\Z)',text,re.M|re.S):
        rows[name]='\n'.join(line for line in raw.splitlines()
                              if not line.startswith('note: run with `RUST_BACKTRACE=1`')
                              and line.strip()!='Blocking waiting for file lock on package cache').strip()
    return rows

def collect():
    result={name:read(name) for name in ['reference','linked','dependent','linked-web',
            'linked-forma','extended-unit','linked-owner','owner-unit','capture-owner','capture-linked','capture-stock','stock-dependent','bypass']}
    result['stock-web']=read('stock-web')
    for variant in ['stock','broad','scoped','owners']:
        result['probe-'+variant]=read('probe-'+variant)
        assert result['probe-'+variant]['exit']==0
    for a,b in [('linked','reference'),('linked-forma','reference'),('linked-owner','reference'),('dependent','stock-dependent'),('linked-web','stock-web')]:
        if b not in result: continue
        first,second=result[a],result[b]
        first['only_linked']=sorted(set(first['failures'])-set(second['failures']))
        first['only_stock']=sorted(set(second['failures'])-set(first['failures']))
        x,y=diagnostics(first),diagnostics(second)
        common=x.keys()&y.keys()
        first['matching_diagnostics']=sum(x[k]==y[k] for k in common)
        first['changed_diagnostics']=sorted(k for k in common if x[k]!=y[k])
    pinned=(root/'oracle/calls.tsv').read_bytes()
    assert pinned==(work/'capture-stock.tsv').read_bytes()
    assert pinned==(work/'capture-linked.tsv').read_bytes()
    assert (work/'capture-stock.jsonl').read_bytes()==(work/'capture-linked.jsonl').read_bytes()
    assert pinned==(work/'capture-owner.tsv').read_bytes()
    assert (work/'capture-stock.jsonl').read_bytes()==(work/'capture-owner.jsonl').read_bytes()
    result['public_calls']=dict(rows=len(pinned.splitlines())-1,vectors='oracle/calls.tsv',exact=True)
    for name,run in result.items():
        if name=='public_calls': continue
        assert run['binaries']>0 and run['passed']+run['failed']>0,name
        assert run['failed']==len(run['failures']),name
        assert run['exit']==(101 if run['failed'] else 0),name
        if name.startswith('capture-') or name.endswith('-unit'): assert not run['exit'],name
    mismatches={}
    for name,base in [('linked','reference'),('linked-forma','reference'),('linked-owner','reference'),
                      ('dependent','stock-dependent'),('linked-web','stock-web')]:
        a,b=result[name],result[base]
        for field in ('passed','failed','ignored','failures','binaries','exit'):
            if a[field]!=b[field]:
                mismatches.setdefault(name,[]).append(field)
    result['mismatched_fields']=mismatches
    assert result['bypass']['failures']==['kept_style_edits_compare_script_parts_and_viewport_policy']
    result['discarded_result']=read('probe-discarded')
    result['stock_answer']=read('probe-rust-answer')
    assert result['discarded_result']['failures']==['tokens::audit_pair_wire']
    assert result['stock_answer']['exit']==0 and result['stock_answer']['passed']==1
    result['linked_sites']={k:json.loads((work/(k+'.sites')).read_text()) for k in ('broad','scoped','owners')}
    for profile,sites in result['linked_sites'].items():
        for op in ['web_design_payload','web_design_event','web_design_table','web_design_prepare_token_edit']:
            found=[n for name,n in sites.items() if name.endswith(':'+op)]
            assert found and all(found),(profile,op,found)
    challenges={k:json.loads((work/(k+'.challenges')).read_text()) for k in result['linked_sites']}
    challenged=set().union(*(set(rows) for rows in challenges.values()))
    required={site.split(':')[-1] for sites in result['linked_sites'].values() for site in sites}
    assert required==challenged,sorted(required-challenged)
    result['cargo_challenges']=dict(entries=len(required),refused=len(challenged),tests=challenges)
    return result

def require_match(result):
    if result['mismatched_fields']:
        raise SystemExit('Linked and stock suites differ: '+str(result['mismatched_fields']))

def compare():
    result=collect()
    require_match(result)
    return result

def broad():
    stage_tree()
    edits()
    install(tree,dest)
    execute('linked',True,extra=targeted)
    witness.supplemental(dest/'web/src','broad')
    execute('dependent',True,routes)
    execute('linked-web',True)
    witness.save('broad',dest/'web/src',['probe-broad','linked','dependent','linked-web'])

def run():
    stock()
    broad()
    scoped()
    negative()
    # check.finish writes the observations before enforcing the same comparison.

if __name__=='__main__':
    for step in sys.argv[1:]:
        {'owned':owned,'scoped':scoped,'negative':negative,'stock':stock,'compare':compare}[step]()
