"""Collect failed assertions, including reference failures, without changing the gate."""
import json, re, os, sys
from pathlib import Path
from integration import work, suite, full, cargo, targets, capture, copy_tree, tree, root


def clean_log(s):
    for value,key in [(str(work),'TMPDIR'),(str(root),'RUST_TREE'),(str(Path.cwd().parent),'WEB'),
                      (os.environ['CARGO_TARGET_DIR'],'CARGO_TARGET_DIR'),(os.environ['HOME'],'HOME')]:
        s=s.replace(value,'$'+key)
    return re.sub(r"\(\d{6,}\) panicked", "(thread) panicked",s)


def record(label, stats):
    stats=json.loads(clean_log(json.dumps(stats)))
    if stats['exit']:
        s=clean_log((work/(label+'.log')).read_text())
        failures=re.findall(r'(?ms)^---- .*? stdout ----\n.*?(?=^---- |^failures:|^test result:|\Z)',s)
        errors=re.findall(r'(?m)^error[^\n]*',s)
        out=Path('oracle/failures')/(label+'.txt')
        out.parent.mkdir(exist_ok=True)
        # Avoid unbounded serialized fixture dumps. Keep the exact start
        # of each assertion and the tail containing its failure reason.
        def excerpt(part):
            if len(part)<=4000: return part
            return part[:2200]+'\n[... middle omitted ...]\n'+part[-1400:]
        body='\n'.join([excerpt(f) for f in failures]+errors) or s[-4000:]
        out.write_text('\n'.join(l.rstrip() for l in body.splitlines()).rstrip()+'\n')
        stats['output']=str(out)
    return stats


def reference():
    copy_tree()
    for name,pkg in [('stock-dependent','exact-web-routes-check'),('stock-web','exact-static-web')]:
        full(name,pkg)


def compare(stage,run):
    from adapter.install import install
    if sys.argv[1:]==['compare']:
        # A split run can begin verifying K while the stock build runs.
        import time
        summary=work/'stock-web.json'
        log=work/'stock-web.log'
        deadline=time.monotonic()+3600
        while not (summary.is_file() and log.is_file() and
                   summary.stat().st_mtime_ns >= log.stat().st_mtime_ns):
            if not log.is_file() or time.monotonic()>=deadline:
                raise RuntimeError('compare requires a stock run in this scratch directory')
            time.sleep(1)
    for label in ['stock-web','stock-dependent']:
        stage[label]=record(label,json.loads((work/(label+'.json')).read_text()))
    from locationcheck import location
    stage['location']=location(run)
    # Restore the supplied tree after fixtures which write under their root.
    copy_tree()
    stage['capture']=record('capture',capture())
    assert stage['capture']['passed']
    assert (work/'observed.tsv').read_bytes()==Path('oracle/observed.tsv').read_bytes()
    ignored=['--test','pages','pages_builds_its_first_paint']
    stage['ignored-reference']=record('ignored-reference',suite('ignored-reference',cargo+ignored,True,['--ignored']))
    install(run)
    stage['assigned']=record('assigned',suite('assigned',cargo+targets))
    assert stage['assigned']['passed'] and stage['assigned']['calls']
    stage['ignored-linked']=record('ignored-linked',suite('ignored-linked',cargo+ignored,False,['--ignored']))
    stage['entries']=sorted(set(l.split('\t')[-1] for l in (work/'assigned.trace').read_text().splitlines()))
    assert {'web_url_inputs_read','web_pages_segments'} <= set(stage['entries'])
    stage['bypass']={}
    for name,args in [
        ('web_pages_segments',['--test','static_data_pages','in_tree_static_blog_fixture_publishes_zero_js_exact_path_articles']),
        ('web_static_pages_read',['--test','static_data_pages','in_tree_static_blog_fixture_publishes_zero_js_exact_path_articles']),
        ('web_native_route_prove',['--test','root-static','static_route_reasons_cover_every_proof_stop']),
        ('web_pages_patch',['--lib','head::tests::seeded_head_hooks_refuse_missing_and_duplicate_anchors'])]:
        stage['bypass'][name]=record('skip-'+name,suite('skip-'+name,cargo+args,fault=name))
    for label,pkg in [('dependent','exact-web-routes-check'),('web','exact-static-web')]:
        linked=record('linked-'+label,full('linked-'+label,pkg))
        stage['linked-'+label]=linked
        stock=stage['stock-'+label]
        linked['new_failures']=sorted(set(linked['failures'])-set(stock['failures']))
        linked['missing_failures']=sorted(set(stock['failures'])-set(linked['failures']))
    from receipts import receipts, module_tests
    stage['by_test']=receipts(work)
    stage['module_tests']=module_tests(work)
    stage['complete']=all(stage[name]['exit']==0 and stage[name].get('passed') and
                          stage[name]['traced_entries'] for name in ['linked-web','linked-dependent'])
    return stage['complete']
