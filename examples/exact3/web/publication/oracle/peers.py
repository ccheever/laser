"""Exercise the actual peer contracts on admitted rows and synchronous replies."""
from collections import defaultdict
from pathlib import Path
from test_report import complete
import json, os, subprocess, sys, tempfile
from stage import prepare

web=Path('..').resolve()
sys.path.insert(0,str(web/'oracle'))
import join

def selected(path,*names):
    src=web/path
    decls=dict(join.declarations(src.read_text(),src,defaultdict(dict)))
    return '\n'.join(decls[name] for name in names)

def adapter(work):
    publication=prepare(work).replace('from "types.lsrk" import ', 'from "types.lsrk" import WebProgress, ',1)
    return '\n'.join([
        publication,
        selected('data/vendor/plan/types.lsrk','PLAN_NONE'),
        selected('data/entry.lsrk','web_data_resource_op'),
        selected('data/fold.lsrk','web_rust_bake_entry_fold'),
        selected('nodes/bytes.lsrk','web_nodes_space','web_nodes_next'),
        selected('nodes/elements.lsrk','web_nodes_in','web_nodes_void'),
        selected('projection/bytes.lsrk','web_projection_put','web_projection_quote'),
        selected('projection/page.lsrk','web_projection_number','web_projection_key','web_projection_span',
                 'web_projection_open','web_projection_close','web_projection_page'),
        selected('projection/document.lsrk','WEB_PROJECTION_SLIDER','web_projection_document'),
        (web/'output/publish.lsrk').read_text(),
        selected('publication/oracle/policy.lsrk','web_publication_test_census','web_publication_test_draft'),
        *(p.read_text() for p in sorted(Path('repro').glob('*.lsrk')))
    ])

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as dest:
    work=Path(dest)
    src=work/'peers.lsrk'
    src.write_text(adapter(work))
    result=subprocess.run([os.environ['LASER'],'test',src,'--json'],text=True,stdout=subprocess.PIPE)
    info=json.loads(result.stdout)
    assert result.returncode==0 and info['ok'] and info['passed']==8,info
    complete(info,src)
    print(info['passed'],info['arms'])
