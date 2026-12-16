"""Join private provider declarations in their supplying order."""
from pathlib import Path
import re,shutil

def stage(work):
    for path in [Path('../types.lsrk'),Path('row.lsrk'),*[Path('../shared/'+n+'.lsrk') for n in ('hooks','reorder','revisions')],*Path('vendor/base').glob('*.lsrk')]:
        shutil.copyfile(path,work/path.name)

def source(document=True):
    def read(name): return Path(name+'.lsrk').read_text()
    def selected(name,names):
        parts=re.split(r'(?=^(?:pub )?fn )',read(name),flags=re.M)
        return '\n'.join(next(p for p in parts if re.match(r'(?:pub )?fn '+n+r'\b',p)) for n in names.split())
    provider='vendor/scene/'
    parts=[
           read(provider+'types'),selected(provider+'reorder_payload','scene_utf8'),
           'const SCENE_BACK_GUARDED: u32=2147483648\n',
           selected(provider+'revision','scene_table_bit scene_node_key scene_stack_order'),
           read(provider+'entry_index').split('fn scene_unbound(')[0],
           *[read(provider+name) for name in ('bytes','read','sides','snapshot')]]
    imports='from "types.lsrk" import AppleReorderRow, AppleRevision, AppleHeld, AppleRequest, AppleCompletion, AppleSpan\nfrom "row.lsrk" import apple_snapshot_layout\n'
    imports+='from "text.lsrk" import base_validate\nfrom "pull.lsrk" import base_pull\nfrom "json.lsrk" import base_unquote\n'
    imports+='from "hooks.lsrk" import apple_shared_hook_reorder_visit, apple_shared_hook_begin, apple_shared_hook_finish\n'
    imports+='from "reorder.lsrk" import AppleVisited, apple_shared_reorder_collect, apple_shared_reorder_find, apple_shared_reorder_id, apple_shared_reorder_clear\n'
    imports+='from "revisions.lsrk" import apple_shared_revision_find, apple_shared_revision_live, apple_shared_held_install, apple_shared_revision_lend, apple_shared_revision_drop\n'
    if document:
        imports=imports.replace('import base_unquote','import base_unquote, base_quote')
        imports+='from "number.lsrk" import base_digits, base_display\n'
    return imports+'\n'.join(p.replace('@export_abi\n','') for p in parts)+'\n'+read(provider+'pixel_grid')+'\n'+'\n'.join(
        read(f) for f in ('admission','forest','geometry','observation','visitor','hit','offsets','held','handoff','visibility','paint'))+('\n'+read('document') if document else '')

def verify_providers():
    scene=Path('../../scene')
    base=sorted(Path('../../base/snapshot').glob('[0-9][0-9][0-9]'))[-1]
    for file in Path('vendor').glob('*/*'):
        upstream=base if file.parent.name=='base' else scene
        assert file.read_bytes()==(upstream/file.name).read_bytes(),file
    return base.name


def private():
    import json
    row=next(json.loads(x) for x in Path('oracle/vectors.txt').read_text().splitlines() if x.startswith('["turn"'))
    assert row[8]==[0,1]
    raw='b"'+''.join('\\x%02x'%x for x in row[2])+'"'
    return Path('oracle/private.lsrk').read_text().replace('APPLE_SAMPLE_PACKET',raw)
