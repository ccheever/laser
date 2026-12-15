"""Compare public session results on identical editor buffers in both scratch trees."""
from pathlib import Path
import hashlib
import os
import shutil


def compare(work,stage,run):
    from integration import command
    outputs = []
    for name in ['oracle-tree','reference']:
        tree = work/name
        target = tree/'web/tests/census_editor_conformance.rs'
        assert not target.exists()
        output = work/(name+'.editor')
        output.unlink(missing_ok=True)
        (work/'calls.tsv').write_text('')
        shutil.copyfile('oracle/editor.rs',target)
        try:
            log = run(*command('exact-static-web',['--test','census_editor_conformance']),
                      cwd=tree,env=dict(os.environ,WEB_LIB_DIR=str(work),
                      EDITOR_OBSERVATIONS=str(output),
                      NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"'))
        finally:
            target.unlink()
        assert '1 passed' in log
        rows = output.read_text().replace(str(tree),'$RUST_TREE').splitlines()
        assert rows
        outputs.append(rows)
    assert len(outputs[0])==len(outputs[1])
    for a,b in zip(*outputs):
        assert a==b,(a,b)
    bindings = sorted({s.split('\t')[-1] for s in (work/'calls.tsv').read_text().splitlines()})
    assert {'web_census_begin','web_census_complete','web_check_source'} <= set(bindings),bindings
    stage['editor'] = dict(observations=len(outputs[0]),observed=bindings,
                           sha256=hashlib.sha256('\n'.join(outputs[0]).encode()).hexdigest())
